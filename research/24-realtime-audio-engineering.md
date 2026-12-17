# Real-Time Audio Engineering for a Massively Polyphonic VPO

## Summary

A pipe organ engine is a deadline-driven audio system, not merely a collection of sample players. At 48 kHz, a 64-frame callback has 1.33 ms to complete; at 128 frames it has 2.67 ms. Every callback must meet its deadline even during note-on bursts, stop changes, release tails, disk pressure, CPU migration, and unrelated system activity. Average CPU usage is therefore a weak success metric: worst-case callback duration, deadline-miss rate, and audible behavior under stress matter more.

The strongest architecture is a small, predictable device callback that consumes already-rendered audio, combined with bounded, preallocated worker jobs and an explicit deadline policy. Never let the device callback wait for workers, storage, locks, allocation, or GPU completion. Parallel rendering may improve total throughput, but synchronization and straggling workers can make it less reliable than a single thread at small blocks. Use it only with measured job granularity, bounded queues, and a defined fallback for incomplete work.

Platform audio stacks can support low latency, but they do not make application code real-time safe. Linux PipeWire can request elevated scheduling via rlimits, RTKit, or the realtime portal; PREEMPT_RT improves kernel preemptibility but hardware, firmware, drivers and power management remain potential sources of jitter. Windows offers WASAPI exclusive and low-period shared-mode paths plus MMCSS; CoreAudio provides Audio Workgroups for coordinating auxiliary real-time threads. Maintain native backends and expose honest latency/underrun diagnostics rather than promising a universal buffer size.

For sample playback, RAM capacity and memory access patterns are first-order design variables. Hauptwerk explicitly keeps samples in RAM and describes typical polyphony targets from hundreds to tens of thousands, depending heavily on release duration, microphone perspectives and simultaneous layers [1]. This is a useful workload reference, not a universal benchmark. Schwellwerk should benchmark its own representative organ workloads. Favor contiguous per-voice state, prefetch-friendly sample access, SIMD mixing/interpolation, and a hybrid residency model that pins attack/loop regions while streaming long tails safely ahead of playback. GPU computation is promising for large batched transforms, convolution, and spatial processing, but sample-by-sample voices have small, irregular workloads and hard deadlines; a GPU must never be on the critical path without a CPU fallback.

## Detailed findings

### 1. Deadline math, latency, and what “real time” means

The callback period is the hard budget for producing each block: `frames / sample_rate`. At 44.1 kHz, 32/64/128/256/512 frames correspond to approximately 0.73/1.45/2.90/5.80/11.61 ms; at 96 kHz they are 0.33/0.67/1.33/2.67/5.33 ms. These are periods, not total end-to-end latency. Driver buffering, server graph quantum, converters, output buffering and acoustic propagation add further delay [2].

For a played note, perceived response comprises input/MIDI transport, event scheduling, audio buffering and output path. The organ engine should timestamp events and apply them at a sample offset inside the next render quantum, rather than waiting for the next block boundary. A 128-frame block at 48 kHz is 2.67 ms, so block-quantized control alone can add up to one period of onset uncertainty. MIDI hardware and audio driver buffering may add more.

Ross Bencina’s key rule remains apt: “If you don’t know how long it will take, don’t do it.” Avoid operations in the callback whose duration depends on scheduling, I/O, lock contention, allocator state, page faults or data-dependent pathological behavior [2]. A callback can be mathematically fast on average yet fail on rare spikes. Instrument callback duration distributions (including p99.9, p99.99 and maximum under stress), worker completion lateness, underruns and dropped events; never report only aggregate CPU percentage.

The deadline budget also constrains multithreading. A 1 ms callback cannot spend 0.8 ms dispatching jobs and waiting for a worker that occasionally takes 1.2 ms. The main thread’s completion deadline is the same as the hardware period, so scheduling overhead and tail latency matter as much as total throughput.

### 2. Real-time-safe programming and cross-thread state

Treat the device callback as a restricted execution context:

* No heap allocation/deallocation, file or network I/O, logging, UI work, waits, mutex acquisition, joins, or exceptions.
* Preallocate voice pools, job descriptors, mix buffers, queues and scratch buffers during setup. Make capacity limits explicit and handle overflow deterministically.
* Avoid page faults by pre-touching hot buffers and (where policy permits) locking a bounded working set in memory. Do not lock every large sample set blindly; operating-system memory pressure still matters.
* Keep callback code and its call graph auditable. “No allocation” must apply transitively to dependencies, not just the visible callback function.

For small scalar parameters, atomics are usually appropriate, but C++ `atomic` does not imply lock-free: check `is_always_lock_free` or `is_lock_free` for types used in real-time paths [3]. For event/control exchange, bounded SPSC ring buffers are a robust default. One producer and one consumer avoid the more complicated semantics of MPSC queues. Specify overflow behavior: coalesce replaceable controls, preserve note-off safety, and report dropped noncritical telemetry.

For larger persistent objects—configuration snapshots, stop maps, DSP graphs—prefer immutable snapshots with safe reclamation, double/triple buffering, or a carefully designed RCU-like scheme. Timur Doumler’s RCU discussion emphasizes that the hard part is deferred reclamation: the audio reader must neither block nor free memory, and the writer must not reclaim an object still in use [4]. Do not casually put `shared_ptr` loads into the callback: reference-count operations and final destruction can be unsuitable, and implementations may not be lock-free. Reclaim retired snapshots on a non-real-time thread after readers are known to have moved on.

Queue algorithms need memory-ordering correctness and cache-line-aware layout. Rigtorp reports an SPSC test improving from about 5.5 million to 112 million items/s after caching remote indices to reduce cache-coherency traffic on a Ryzen 9 3900X; this is a specific microbenchmark, not an audio throughput guarantee [5]. It shows that cache-line ping-pong can dwarf the nominal cost of atomics. Separate producer and consumer indices, batch operations where possible, and benchmark on target CPUs.

### 3. Parallel voice rendering: throughput versus deadline certainty

Voice DSP is parallel in principle: independent pipes can render independently before mixing. In practice, tasks vary in cost (resampling ratio, channel count, release state, modulation, filters), and the callback has a fixed deadline. A conventional work-stealing pool improves load balance but has nondeterministic queueing and wake-up behavior. Sleeping workers that must be awakened for every short block can cost a meaningful fraction of a 1–3 ms period.

A practical design is a persistent pool with workers already awake or efficiently signaled, fixed-capacity per-worker queues, and coarse enough jobs to amortize dispatch. Partition by stable groups such as windchest/audio group or chunks of voices, while measuring imbalance. Avoid one task per voice per block if the task count becomes large. Use per-worker scratch/mix buffers to avoid atomic accumulation into shared outputs; reduce those buffers in a deterministic final stage.

There are two broad topologies:

1. **Callback-led synchronous fan-out:** callback dispatches jobs, works on its own partition, then waits for workers. This can use cores efficiently but makes the slowest worker determine the deadline. It is acceptable only if wait is bounded by a deadline and the fallback is defined.
2. **Pipelined rendering:** workers render block N+1 while the device consumes block N. This can hide worker jitter but adds at least one block of latency and requires safe event look-ahead. It is attractive for organ playback where a few milliseconds may be tolerable, but user-selectable latency and sample-accurate event scheduling are needed.

Apple explicitly supports parallel/asynchronous real-time threads associated with Audio Workgroups, so the scheduler can understand that related threads share an audio deadline [6]. This is not a generic solution to unbounded waits, and the app still has to bound work and synchronize correctly. Blue Cat Audio documents practical Apple Silicon multicore dropouts and the need to join appropriate audio threads to workgroups; this is a vendor report, useful as a compatibility warning rather than an independent platform guarantee [7].

On all platforms, define “worker missed deadline” behavior. Options include using the previous block for a tiny amount of concealment, fading or silencing missing contributions, bypassing nonessential effects, or reducing polyphony via release-voice stealing. Never stall the hardware callback indefinitely waiting for a late worker. A missed job is a measurable fault that should trigger diagnostics and a safe response.

### 4. Sample access, memory bandwidth and cache locality

Hauptwerk’s published technical background explains that voice demand includes release samples: a wet organ with two-second releases can retain voices long after key release. Its illustrative arithmetic estimates 400 voices for four-note chords, ten stops, five chord events per second and two-second tails; it recommends hardware capable of roughly three times typical expected polyphony for headroom [1]. It gives rough workload guidance ranging from 500+ voices for medium dry sets to 8,000–20,000+ for very large wet multi-perspective instruments. It also states that its samples are held in RAM rather than streamed from disk, trading RAM capacity for reliable high polyphony [1]. These vendor figures are recommendations, not controlled cross-product benchmark results.

A sample voice often performs little arithmetic relative to its data fetches: fetch neighboring sample points, interpolate, apply gain/envelope/panning, and add to output. Randomly interleaved voice state and sample locations can produce cache misses and stall execution even when theoretical FLOPs are abundant. With 1,000 mono voices at 48 kHz, each voice reads at least one sample per output frame; at float32 that is a nominal 192 MB/s of sample values before interpolation neighbors, stereo, multiple perspectives, cache-line overfetch, output writes and effects. For 4,000 stereo voices the corresponding raw single-read figure is 3.07 GB/s. This calculation is a lower-bound estimate, not a measured DRAM requirement: sample reuse/caches, compressed data, block sizes and resampling patterns change it substantially.

Use structure-of-arrays or hybrid layouts for hot voice fields: positions, increments, gains, envelopes and output routing in dense arrays allow contiguous access and vector processing. Keep cold metadata (sample identifiers, GUI labels, rare modulation settings) separate. Group voices by compatible processing path—channel count, interpolation kernel, sample residency, output bus—to reduce branching and improve SIMD occupancy. Avoid over-grouping if it creates expensive voice migration or poor load balance.

SIMD is particularly natural for mixing and interpolation across several independent voices or output frames. AVX2 handles eight float32 lanes; AVX-512 handles sixteen; ARM NEON handles four float32 lanes (128-bit). These lane counts are theoretical widths: gathers, irregular sample addresses, masks, tails and memory pressure can erase much of the gain. Benchmark scalar and SIMD paths with realistic voice distributions, not synthetic aligned arrays alone. Consider vectorizing across voices for independent positions, or across adjacent output frames when interpolation state permits. SIMD mixing can sum multiple voice contributions into a voice/group accumulator, then perform a controlled reduction.

Do not assume AVX-512 is always faster or always slower. Measurements on Intel client Ice Lake/Rocket Lake show little or no AVX-512 frequency-license penalty in tested configurations, but the author cautions that thermal and power limits remain relevant [8]. Older/server generations can behave differently. Runtime dispatch and per-architecture benchmarks should decide; maintain a portable scalar/NEON/AVX2 path.

For large sample sets, a hybrid residency strategy could improve both memory footprint and startup. Keep attack/transient samples and loop working sets resident/pinned; asynchronously prefetch likely upcoming blocks for sustained/release playback; use larger streaming blocks and multiple buffers to tolerate storage latency. The callback must consume only data guaranteed available. Hauptwerk prioritizes fully resident samples for reliability [1]; GrandOrgue discussion similarly warns that OS paging under memory pressure can produce glitches, and that active polyphony, not just sample-set size, determines playback demand [9]. Any streaming design must be tested under cold-cache, memory pressure and storage contention.

### 5. Linux: ALSA, JACK, PipeWire, RTKit and PREEMPT_RT

ALSA gives direct device access and can minimize server graph overhead, while JACK and PipeWire add routing and shared graph functionality. PipeWire’s real-time module configures processing threads for real-time scheduling and can use `RLIMIT_RTPRIO`, the realtime portal or RTKit depending on system setup [10]. RTKit grants limited scheduling privileges; direct rlimits can allow configured priorities without the D-Bus service. Applications should detect whether they actually obtained the requested scheduling policy and priority and explain failures in UI.

The Linux audio ecosystem’s own guidance emphasizes that an RT kernel is not always required: JACK can use real-time scheduling on a normal kernel when permissions are configured [11]. PREEMPT_RT makes kernel execution more preemptible and improves determinism, but does not guarantee a given latency on every machine. Bootlin describes PREEMPT_RT’s threaded interrupt handlers and priority inheritance, and notes that hardware, drivers and firmware still determine observed maxima [12]. It also provides an example where a platform’s CPU governor correlated with maximum latency around 500 µs versus 50 µs under a performance governor. Treat that as a platform-specific illustration, not a universal ratio.

RTKit, `RLIMIT_RTPRIO`, `RLIMIT_MEMLOCK`, device IRQ priorities, CPU idle states, USB behavior and CPU frequency policies all influence the practical system. Avoid instructing users to blindly disable safety throttling or use maximum FIFO priority: a runaway real-time thread can starve the desktop. Offer a diagnostic mode and conservative priority defaults. On PipeWire, allow users to choose the graph quantum and inspect actual rate/quantum; a 128-frame quantum at 48 kHz is 2.67 ms, but graph and device buffering may make total latency larger.

Validate scheduling with `cyclictest`/`rtla` under load, but also run an application-level stress test: organ tutti, rapid chord changes, stop changes, release tails, GUI interaction, disk activity and memory pressure. Kernel wake-up latency is only one part of the pipeline.

### 6. Windows: WASAPI and ASIO

WASAPI exclusive gives an application exclusive use of the endpoint, potentially direct access to a low-period path. Microsoft recommends querying the device period and buffer support rather than assuming a fixed value. Since Windows 10, `IAudioClient3` can request low-period shared-mode operation, potentially approaching exclusive-mode latency while retaining system mixing; Microsoft specifically advises testing this before requiring exclusive mode [13]. The right mode depends on device drivers and whether the user values system audio mixing or exact-format output.

Microsoft’s WASAPI guidance describes event-driven buffer servicing and MMCSS task registration such as “Pro Audio” to improve scheduling for low-latency streams [13]. MMCSS prioritizes time-sensitive multimedia threads while retaining CPU access for other work; its categories and scheduling priorities are configurable by Windows [14]. ASIO remains important for professional interfaces, with driver-controlled buffer sizes and scheduling. Do not assume ASIO always beats a well-supported WASAPI low-period path; measure round-trip/output latency and glitch rate for real devices.

Provide a graceful fallback chain: ASIO when available, WASAPI exclusive where suitable, WASAPI shared low-period, then shared default. Report negotiated buffer period and sample rate. When device changes invalidate the stream, recover outside the callback and make state transitions safe.

### 7. macOS: CoreAudio and Audio Workgroups

CoreAudio is the native low-latency API. Audio Workgroups allow auxiliary real-time threads to be associated with the device’s I/O deadline, so the OS scheduler knows that they participate in the same render cycle [6]. Apple documents joining parallel real-time threads to the device workgroup and creating separate workgroups for asynchronous intervals [6]. For a standalone VPO, this provides a supported route for worker scheduling on modern macOS; still avoid waiting on arbitrary threads and test on both Intel and Apple Silicon.

The platform’s heterogeneous P-core/E-core scheduling and OS evolution are important considerations. Blue Cat Audio reports multicore dropouts on Apple Silicon in certain CoreAudio app/plugin configurations and says Audio Workgroups addressed their observed cases, while also describing gaps for some plugin formats [7]. Schwellwerk is a standalone instrument, so native CoreAudio integration can avoid some plugin-host limitations, but should not assume every asynchronous pool is scheduled correctly without explicit workgroup participation.

### 8. Denormals, CPU frequency, SIMD and power

Very small floating-point values can occur naturally in decaying envelopes, filters, reverb and release tails. On some x86 processors, subnormal arithmetic can be dramatically slower; FTZ (flush-to-zero) and DAZ (denormals-are-zero) modes avoid that cost, with a numerical behavior change that is generally inaudible for audio amplitudes far below the noise floor [15]. Configure floating-point mode per audio/worker thread, because the mode is thread-local on common architectures. Do not set broad compiler fast-math flags without auditing numerical effects across the DSP engine.

CPU frequency scaling and deep idle states can add wake-up and ramp delays. Linux PREEMPT_RT guidance recommends validating performance under actual conditions; a high-performance governor can improve predictability at increased power/heat [12]. On laptops, thermal throttling may erase the apparent benefit of high initial turbo. Provide a “low latency / performance” hint rather than forcing system-wide settings.

SIMD’s wider lanes do not automatically improve real-time reliability. Compare performance at sustained thermal state, with all worker cores active, not a short benchmark burst. Include integer/control overhead and memory behavior. Benchmark on Intel AVX2, AVX-512-capable CPUs, AMD AVX2/AVX-512 CPUs, and Apple/ARM NEON-class systems.

### 9. GPU audio: where it helps and where it does not

GPU Audio Inc. markets a cross-platform SDK and reports sub-millisecond processing, thousands of simultaneous convolutions and large acceleration factors for FIR workloads [16]. These are vendor claims; independent, workload-specific measurements are still needed. GPU execution can be attractive where many independent channels share a large block transform or long convolution, such as room simulation, spatial rendering, or large partitioned convolution.

For a sampler, the unfavorable features are irregular memory reads, small per-voice computations, frequent block boundaries, host/device transfer and launch/scheduling latency. A high-voice-count organ may expose batch parallelism, but each voice needs distinct sample positions, envelopes and release state. Moving sample data to GPU memory may duplicate a vast sample library or compete with graphics workloads. Integrated-memory Apple GPUs reduce explicit copy costs but do not remove scheduling, contention or deadline concerns.

A 2025 GPU Audio SDK announcement describes support at 96-frame buffers/96 kHz (about 1 ms per buffer) on target platforms, but that is not evidence that arbitrary whole-organ sample playback meets a hard callback deadline [17]. GPU acceleration should be an optional backend for sufficiently large, batchable DSP stages with a measured crossover, explicit latency accounting, and CPU fallback. Do not make note-on attacks or the only audio output depend on GPU completion.

## Implications for Schwellwerk

1. **Define measurable targets.** Specify user-facing modes (for example, “Responsive” and “Maximum reliability”), buffer-period goals, and stress-test polyphony. Measure p99.99/max callback time and underruns on supported reference hardware. A plausible initial target is stable 64–128-frame rendering at 48 kHz on modern machines, while transparently allowing larger periods on constrained systems; this needs validation, not a blanket promise.
2. **Keep the device callback small and failure-tolerant.** It should drain bounded events, schedule/render or consume prepared blocks, mix to output, and return. No locks, allocation, disk access, or unbounded waiting. Define safe handling for queue overflow, missing sample data and worker deadline misses.
3. **Separate sample residency from playback scheduling.** Cache attacks and imminent loops in resident memory; prefetch long segments ahead of the playhead on I/O workers; expose memory usage and streaming status. If sample data is absent, use a graceful defined fallback (fade/voice drop), never block the callback.
4. **Build a benchmark suite early.** Use real organ registrations and MIDI stress sequences, including full-organ chords, rapid repeated notes and releases, multi-perspective stereo, couplers, tremulants, and stop changes. Report voice-seconds, channel-perspective count, interpolation mode, memory bandwidth/cache misses, CPU frequency and thermal state. Compare a single-thread baseline to parallel modes.
5. **Treat polyphony as a musical quality policy.** Release tails count as voices; prioritize held notes and new attacks over low-level old releases. Use deterministic, perceptually weighted voice stealing before overload. Hauptwerk’s published three-times-headroom recommendation is a useful point of comparison but should not be copied without Schwellwerk-specific workload data [1].
6. **Use SIMD selectively and portably.** Preserve scalar reference kernels for correctness, then add vector kernels for mixing, interpolation and common filter operations. Dispatch at runtime; test numerical error, denormal behavior, tails and CPU frequency effects.
7. **Design native platform backends.** Linux: PipeWire first, JACK-compatible operation and optional direct ALSA; Windows: ASIO plus WASAPI shared-low-period/exclusive; macOS: CoreAudio with Audio Workgroups. Always show negotiated rate, period and effective estimated latency.
8. **Expose diagnostics, not tuning folklore.** Show callback load/headroom, peak duration, xruns, worker lateness, active/release voices, memory residency and audio backend. Offer guided advice when scheduling privilege or memory locking is unavailable. Avoid promising that an RT kernel, ASIO driver or “performance” mode alone fixes glitches.
9. **Keep GPU optional.** Evaluate GPU for long convolution/spatial work after CPU profiling. The CPU voice renderer should remain complete and deterministic, with GPU processing treated as an optional accelerator rather than a required component of live note production.

## Open questions

* What is the actual per-voice cost for Schwellwerk’s target sound model: sample interpolation, per-pipe filters, wind interaction, tremulant, stereo perspectives and release handling?
* Which residency model best balances instant attacks, load time and low RAM: whole-sample preload, attack/loop pinning, compressed resident blocks, or adaptive streaming?
* What worker topology gives the best worst-case deadline margin on hybrid CPUs and NUMA desktops? Is synchronous fan-out worthwhile at 64 frames, or should parallelism be reserved for larger periods?
* What is an acceptable latency increase for pipelined rendering, and can MIDI timestamping compensate perceptually?
* How should the engine degrade gracefully at a CPU or memory limit while preserving musical intent? Which releases are perceptually safest to shorten or steal?
* Which SIMD interpolation methods produce the desired spectral/phase quality at practical cost, and how does each perform on AVX2, AVX-512 and NEON?
* What independent benchmarks can validate GPU Audio claims for sample playback, not just convolution or neural DSP?
* Which audio device/backend combinations should be in continuous CI or hardware-in-the-loop testing, and what stress profile best predicts real recital reliability?

## Sources

1. Hauptwerk, “Technical Datasheet: background technical information on computer hardware for Hauptwerk,” https://www.hauptwerk.com/wp-content/uploads/2024/11/HauptwerkBackgroundTechnicalInfoOnComputerHardware.pdf
2. Ross Bencina, “Real-time audio programming 101: time waits for nothing,” http://www.rossbencina.com/code/real-time-audio-programming-101-time-waits-for-nothing
3. Timur Doumler, “C++ in the Audio Industry,” CppCon 2015 slides, https://raw.githubusercontent.com/CppCon/CppCon2015/master/Presentations/C%2B%2B%20In%20the%20Audio%20Industry/C%2B%2B%20In%20the%20Audio%20Industry%20-%20Timur%20Doumler%20-%20CppCon%202015.pdf
4. Timur Doumler, “Thread synchronisation in real-time audio processing with RCU,” Audio Developer Conference 2022, https://adc22.sched.com/event/19whQ/thread-synchronisation-in-real-time-audio-processing-with-rcu-read-copy-update
5. Erik Rigtorp, “Optimizing a Ring Buffer for Throughput,” https://rigtorp.se/ringbuffer/
6. Apple Developer Documentation, “Understanding Audio Workgroups,” https://developer.apple.com/documentation/audiotoolbox/understanding-audio-workgroups ; “Adding Parallel Real-Time Threads to Audio Workgroups,” https://developer.apple.com/documentation/audiotoolbox/adding-parallel-real-time-threads-to-audio-workgroups
7. Blue Cat Audio, “Realtime Audio Multicore Issues for Apple Silicon: End of the Story?,” https://www.bluecataudio.com/Blog/announcements/realtime-audio-multicore-issues-for-apple-silicon-end-of-the-story/
8. Travis Downs, “Ice Lake AVX-512 Downclocking,” https://travisdowns.github.io/blog/2020/08/19/icl-avx512-freq.html
9. GrandOrgue, “Audio Problems with Large Sample Set,” discussion #505, https://github.com/GrandOrgue/grandorgue/discussions/505
10. PipeWire documentation, “RT,” https://docs.pipewire.org/page_module_rt.html
11. JACK Audio Connection Kit, “How do I configure my Linux system to allow JACK to use realtime scheduling?,” https://jackaudio.org/faq/linux_rt_config.html
12. Bootlin, “Linux Real-Time Performance: Enabling PREEMPT_RT and Investigating Latency Spikes,” https://bootlin.com/blog/linux-real-time-performance-enabling-preempt_rt-and-investigating-latency-spikes/
13. Microsoft Learn, “Exclusive-Mode Streams,” https://learn.microsoft.com/en-us/windows/win32/coreaudio/exclusive-mode-streams
14. Microsoft Learn, “Multimedia Class Scheduler Service,” https://learn.microsoft.com/en-us/windows/win32/procthread/multimedia-class-scheduler-service
15. JUCE Forum, “Resolving denormal floats once and for all,” https://forum.juce.com/t/resolving-denormal-floats-once-and-for-all/8241
16. GPU Audio, “GPU-Accelerated Processing,” https://www.gpu.audio/gpu-accelerated-processing
17. GPU Audio, “GPU Audio SDK Released,” https://www.gpu.audio/newsroom/gpu-audio-sdk-released
18. Microsoft Learn, “Low Latency Audio,” https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio
19. ArchWiki, “Professional audio,” https://wiki.archlinux.org/title/Professional_audio
20. SFZTools, “sfizz 0.5.0 release,” https://sfz.tools/news/posts/2020-10-15-sfizz-0.5.0-release/
