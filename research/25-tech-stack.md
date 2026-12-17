# Technology stack choices for Schwellwerk (2026)

## Summary and recommendation

**Recommendation: build the organ engine as a Rust-first, standalone application, with a deliberately small native boundary and a separate plugin-adapter strategy.** Rust is now credible for production audio engines, not merely experiments: it offers explicit ownership, mature lock-free primitives, useful decoding crates, and plugin frameworks capable of shipping CLAP and VST3. However, the surrounding audio ecosystem and the accumulated platform knowledge remain less mature than C++. No language makes real-time code safe automatically: an allocator, lock, page fault, unbounded loop, or blocking disk access in the callback can break audio in any language.

Keep the real-time callback narrow: consume timestamped events, read already-resident/predecoded sample pages, render a bounded block, and publish telemetry. Put sample discovery, decompression, disk I/O, organ loading, UI, and plugin-host work on non-real-time threads. Use a preallocated SPSC queue such as `rtrb`, enforce allocation-free callback tests (for example with `assert_no_alloc`), and design voice/sample handoff with explicit lifetime rules (e.g. `basedrop` or an owned page/cache protocol). `cpal` is a reasonable cross-platform first backend, but retain an abstraction that permits native CoreAudio, WASAPI, ASIO, JACK/PipeWire, or ALSA paths where measurements justify them.

For DSP, begin with stable Rust and scalar/autovectorized kernels; use `wide` for fixed-width SIMD where it pays, or `pulp` for runtime-dispatched native-width kernels. Do not make nightly `std::simd` a foundational requirement. Treat SIMD as a measured optimization: large parts of organ playback are memory/voice scheduling and interpolation, not a single bulk DSP loop.

For the console, **Qt Quick/QML is the lowest-risk choice for a bespoke, beautiful, high-DPI, touch-first interface** if the project accepts the Qt licensing and C++ integration costs. It has a mature retained scene graph, layout, animation, accessibility and native platform support. If maintaining one language and permissive/open licensing matter more, prototype **Slint** and **egui** against real stop jamb designs before deciding: Slint offers a declarative, designer-friendly retained UI, while egui is productive and highly hackable but immediate-mode tradeoffs become consequential for a complex, polished console. Avoid making a webview/Tauri or Flutter the central organ UI unless a strong existing team skill or mobile product requirement outweighs native-audio integration and packaging friction.

Ship **standalone first**. Add CLAP and VST3 as optional integration surfaces after the engine's lifecycle, preset model, and audio-device behavior are stable; add AU on macOS if users demand it. VST3 SDK 3.8.0 moved to MIT in 2025, removing an old licensing obstacle. CLAP remains attractive as a modern permissively licensed format, but host coverage must be checked against the actual target DAWs. A VPO's essential experience—device setup, multiple audio outputs, MIDI mapping, large touch controls, and a full console—is a poor fit for being only a plugin.

This recommendation is a pragmatic starting point, not a claim that Rust is intrinsically faster or that Qt is the only viable GUI. The project should validate both with an early vertical slice and a representative large sample set on ordinary Windows, macOS, and Linux hardware.

## Detailed comparison

### Engine language

| Criterion | Rust | C++20/23 | Zig |
|---|---|---|---|
| Real-time suitability | Excellent when callback rules are enforced; ownership helps reason about state and handoff. No GC or runtime pauses. | Excellent and the most established choice; discipline and tooling must prevent unsafe callback behavior. | Technically capable, explicit control and C interoperability; audio ecosystem and production precedent are much smaller. |
| Ecosystem | `cpal`, `rtrb`, `symphonia`, `fundsp`, `nih-plug` and `assert_no_alloc` provide useful pieces. APIs and maintenance vary; integration may require more bespoke work. | Broadest audio-device, plugin, DSP, UI and host ecosystem. JUCE is a substantial integrated option; RtAudio, PortAudio, miniaudio and CHOC are lighter building blocks. | Small, fast-moving set of audio and plugin experiments; Zig's evolving compiler/package ecosystem increases long-term dependency risk. |
| Safety and concurrency | Strong compile-time ownership and data-race checking reduce classes of bugs. `unsafe` and FFI still require review; real-time boundedness is a design property, not a compiler guarantee. | Maximum library compatibility and control; undefined behavior and lifetime mistakes are easier to introduce. Modern C++20/23 improves expressiveness, not hard real-time guarantees. | Manual control and C interop are strengths; fewer mature domain-specific libraries and less institutional audio knowledge. |
| Hiring / maintenance | Good fit for a new team willing to own integration and teach real-time Rust patterns. | Easiest to recruit audio/DSP expertise and reuse decades of code. | Higher specialist risk for a long-lived consumer application. |
| Recommendation | **Preferred engine language** if Rust expertise is available and interoperability is kept modular. | Strong fallback / strategic alternative, especially if JUCE, Qt, or plugin breadth dominate. | Do not choose as the primary product stack in 2026; revisit if ecosystem and team experience change. |

Rust crates solve discrete problems rather than providing a complete production VPO platform. `cpal` abstracts audio input/output across platforms, but device selection, exclusive/low-latency modes, hotplug behavior, and backend-specific quirks still need testing. `rtrb` provides a real-time-safe SPSC ring buffer; it is appropriate for a constrained producer/consumer edge, not a general cross-thread message bus. `assert_no_alloc` can catch accidental callback allocation in tests. `basedrop` addresses deferred destruction, useful when dropping a large object on the audio thread would be unacceptable. These libraries assist a design; they do not prove deadline safety.

For media, Symphonia is a pure-Rust demuxing/decoding framework with broad formats including WAV, FLAC, AIFF, Ogg/Vorbis, MP3 and MP4, with optional codec features. A VPO should nevertheless use a narrowly defined sample-set ingestion pipeline, validate file formats and metadata before playback, and predecode or cache into an efficient internal representation. `fundsp` is a useful modular DSP library and learning resource, but Schwellwerk's physical/organ-specific model should not be forced into a generic graph abstraction if that compromises scheduling or observability.

C++ remains a rational choice. JUCE offers an extensive application and plugin framework, including plugin hosting and authoring, but its dual GPL/commercial licensing is a product decision: closed-source distribution generally needs a paid license. Its ecosystem lowers implementation risk for audio I/O, plugins and GUI, though a large framework can constrain architecture and bring licensing/upgrade obligations. iPlug2 is a lighter permissively licensed plugin/app framework with CLAP, VST3, AU and other targets. CHOC is a permissively ISC-licensed collection of small audio/platform utilities, not a full product framework. RtAudio and PortAudio are established portable audio I/O libraries; miniaudio is a compact single-file C library with permissive licensing. These libraries can be used selectively rather than adopting a monolith.

Zig is compelling for explicit low-level systems work and C ABI integration, and examples such as `zsynth` and `danzig` demonstrate plugin experimentation. That is not equivalent to a broadly proven ecosystem for shipping a cross-platform organ with host integrations, audio-device setup, file decoding, sample streaming and a touchscreen console. Selecting Zig would mean accepting more foundational engineering and toolchain evolution risk without a demonstrated performance advantage over Rust or C++.

### Plugin formats and product shape

| Format / target | Strengths | Costs and gaps | Schwellwerk posture |
|---|---|---|---|
| Standalone | Full control of audio devices, multiple outputs, MIDI, load-time UX, console layouts, network/control surfaces and update flow. | Must own device setup, packaging, support and lifecycle. | **Primary product.** This is the natural form of a playable VPO. |
| CLAP | Open, modern plugin ABI; strong parameter/event model and growing host support. NIH-plug supports CLAP. | Host adoption is not universal; test DAW and OS coverage before making it a core promise. | Add as a lightweight optional plugin wrapper once engine API stabilizes. |
| VST3 | Very broad desktop host adoption. The VST 3.8 SDK is MIT licensed (released October 2025). | Integration and host-specific behavior remain nontrivial; plugin UI and multi-output routing vary by host. | **High-priority plugin target** for reach. Verify SDK compliance and host tests. |
| AU / AUv3 | Important Apple-platform integration; AU is the native macOS plugin family, AUv3 relevant to Apple's newer plugin model. | Apple-only; distinct validation, signing, sandbox and lifecycle constraints. | Add on macOS if plugin use cases justify cost. |
| AAX / LV2 | AAX matters for Pro Tools; LV2 remains significant in Linux open-source workflows. | Separate SDK/policy and smaller relevance to a standalone organ's core users. | Defer; prioritize based on real demand. |

CLAP and VST3 should not dictate the internal engine model. Make an adapter translate host callbacks, parameters, transport, MIDI and audio buffers to a stable engine API; avoid leaking plugin SDK types into core. The standalone application should remain capable of independent operation, and plugin builds should not silently assume that the host grants exclusive access to all audio outputs or MIDI devices. A plugin version may initially expose one organ instance and a constrained output/console UI, with clear limitations.

The Steinberg VST3 3.8.0 announcement and developer portal confirm the SDK's MIT transition [1, 2]. JUCE's official feature page lists VST3, AU, AUv3, AAX and LV2 support [3], while its licensing page/repository should be reviewed directly before adopting [4]. iPlug2 states support for CLAP, VST3, AUv2/AUv3 and standalone targets under a permissive zlib-like license [5]. NIH-plug documents Rust CLAP and VST3 export [6]. These facts establish feasibility, not equivalent maturity or guaranteed host compatibility.

### GUI: console design, touch and high-DPI

| Option | Visual and interaction model | Advantages | Risks / fit |
|---|---|---|---|
| Qt Quick / QML | Retained, declarative scene graph; custom visual components, animation, responsive layouts. | Mature cross-platform toolkit; strong candidate for a richly skinned stop jamb, resize/high-DPI and touch interaction. Qt/C++ integration is straightforward if engine is C++; Rust can use an FFI boundary. | Commercial/LGPL/GPL licensing requires careful deployment and compliance choices. QML/C++ split adds another language/runtime boundary. |
| Slint | Declarative retained UI, Rust integration, purpose-built for desktop/embedded UI. | Attractive for cohesive custom controls and visual design; can keep most app logic in Rust. | Evaluate licensing tiers and verify maturity/accessibility, complex layouts, input behavior and all target platforms in a real prototype. |
| egui | Immediate-mode Rust GUI; highly productive, easy to embed and customize. | Excellent for tools, diagnostics, configuration screens and early prototypes; Rust-native integration. | A bespoke full-screen console with many moving controls, elaborate skinning, accessibility and responsive touch behavior may demand careful custom work. |
| iced | Rust declarative/Elm-style architecture. | Clear state/update model and native Rust code. | Smaller ecosystem and more design/interaction tradeoffs than established mature UI platforms; test animation and rich graphical jamb workload. |
| Vizia | Declarative reactive Rust GUI. | Native Rust and retained/reactive approach. | Smaller, less proven ecosystem; pin and test versions, especially for a product lifecycle. |
| Dear ImGui | Immediate-mode C++ UI. | Excellent debug/configuration tooling and rapid engineering UI. | Default aesthetic and interaction model are not a finished consumer organ console; substantial bespoke styling and touch work required. |
| Tauri + web UI | HTML/CSS/JS in system webview with Rust backend. | Fast visual iteration, strong web layout ecosystem, potentially familiar UI skills. | Platform webview differences, packaging/runtime dependencies and native audio/UI boundary; do not run engine scheduling through webview messages. |
| Flutter | Custom-rendered cross-platform UI and broad touch/mobile strengths. | High-quality custom graphics and consistent rendering; supports desktop targets. | Dart + Rust/C++ bridge and desktop ecosystem considerations; additional runtime and distribution surface for a desktop VPO. |

For this product, UI evaluation should use real workload requirements, not benchmark demos: at least two console sizes (including 4K/high-DPI), a compact window, touch targets appropriate to the physical display, keyboard/mouse accessibility, scrollable or multi-page stop jambs, organ-specific graphics/skins, live meters, and sustained redraw while audio runs. Stop toggles and sliders must communicate instantly but send bounded, nonblocking commands to the engine. Keep UI state and engine state separate; the GUI must never own or block the audio callback.

Qt Quick is the safest choice for an ambitious visually distinctive interface when licensing is acceptable. QML is designed for animated, scalable custom interfaces, and commercial organ-console software benefits from its mature layout/rendering ecosystem. Slint is the Rust-native option worth a serious spike; egui can be used immediately for developer tooling even if not selected for the final console. Qt licensing options and deployment obligations should be checked against the intended release model, not assumed.

### SIMD and performance

SIMD is useful for interpolation, filters, resampling, mixing and convolution, but optimizing the wrong layer is easy. Voice management, cache misses, memory bandwidth, audio callback scheduling, decode work and oversampling often dominate. First measure realistic polyphony and organ configurations, then isolate hot loops and inspect compiler output/profiles on x86-64 and ARM64.

| Approach | Status / tradeoff | Suggested use |
|---|---|---|
| Compiler autovectorization | Lowest complexity; depends on loop shape, aliasing and target configuration. | Baseline for kernels and often adequate for simple independent sample operations. |
| Rust `std::simd` | Portable SIMD API remains nightly-only/experimental per Rust docs [7, 8]. | Avoid as a stable product dependency; useful for experiments. |
| Rust `wide` | Stable crate API and convenient fixed-width vector types; hardware/operation coverage has limits. | Candidate for simple fixed-width DSP loops after benchmarks. |
| Rust `pulp` | Stable runtime multiversioning; operates at native SIMD width, which changes algorithm shape. | Candidate where runtime CPU dispatch and multiple architectures matter. |
| C++ intrinsics / libraries | Mature compiler and tooling; intrinsics are architecture-specific and need dispatch/fallback management. | Appropriate for measured, isolated kernels if portability is maintained. |

The 2025 Rust SIMD survey describes `std::simd` as nightly-only and discusses `wide` and `pulp` tradeoffs [8]; the official portable SIMD docs likewise mark the API experimental [7]. Do not use dated claims that portable SIMD is stable without checking the current compiler/docs. Keep a scalar reference implementation and compare output/latency across implementations. SIMD paths must preserve numerical behavior sufficiently for organ tuning, low-level signals and deterministic tests.

### Disk streaming and sample storage

| Design choice | Benefit | Main hazard |
|---|---|---|
| Blocking read/decode on audio callback | Simple implementation. | Unacceptable deadline risk: filesystem, decompression, page faults and locks can stall unpredictably. |
| Background worker + bounded page cache | Portable architecture; isolates I/O and decode; straightforward fallback for all OSes. | Must plan prefetch horizon, eviction, underrun signaling, page pinning and memory budget. |
| Linux `io_uring` backend | Batches asynchronous requests via submission/completion rings; Linux-specific [9]. | Not cross-platform, kernel/permission availability varies; async completion still does not guarantee latency. Complexity likely unjustified before profiling. |
| Memory mapping | May reduce explicit copies and simplify random access. | Page faults still occur on access and can block the real-time thread; residency and OS reclaim behavior must be controlled. |

Start with a portable worker-pool streaming layer and a bounded prefetch/page cache, with explicit underrun telemetry and a graceful resident-memory mode for small organs. The callback must never wait for disk or decoder completion. On Linux, evaluate `io_uring` behind the same storage interface only if measurements show meaningful benefit over well-designed asynchronous worker I/O. The `io_uring(7)` interface supports queued requests and completion events, but it is a Linux API, not a universal streaming solution [9]. For macOS and Windows, implement appropriate platform backends only after the portable design is measured.

Sample-set organization and rendering strategy have more impact than the choice of async API. Pack small sample assets into large contiguous containers where this reduces metadata/file-open overhead; use aligned pages, prefetch based on active/recent notes, and avoid head-seeking random I/O. Keep sample decode and any expensive interpolation setup away from the callback. Measure cold-cache and fragmented-disk behavior, not only warm SSD benchmarks.

### Real-world evidence and maturity

| Project | Relevant evidence | What it does (and does not) demonstrate |
|---|---|---|
| Rusty Pipes | A Rust VPO project supports GrandOrgue/Hauptwerk sample formats and advertises disk streaming [10, 11]. | Directly relevant evidence that Rust can deliver a VPO. It does not establish that the specific architecture meets Schwellwerk's quality/performance goals. |
| Meadowlark | Publicly described as an unfinished DAW project written in Rust [12]. | Evidence of experimentation and ambition, not evidence of mature production status. |
| Surge XT | Widely used open-source hybrid synthesizer, primarily C++ [13, 14]. | Strong C++ production precedent for complex real-time instrument DSP and plugin distribution. |
| Ardour | Its development page describes a C++ application with GTK-based UI and audio engine [15]. | Long-running proof of C++ ecosystem breadth and real-world desktop audio maintenance. |
| Zrythm | Official repository/release history reports an evolution from C/GTK toward C++/Qt/QML and JUCE [16, 17]. | Illustrates architecture changes and practical appeal of mature C++ GUI/audio ecosystems; a migration announcement is not a comparative benchmark. |
| Bitwig Studio | Proprietary cross-platform DAW; public descriptions report a mixed C++ engine/UI technology stack [18]. | Demonstrates that audio engine and UI can use different languages, but public implementation details are secondary sources and should not be overclaimed. |
| Zig examples | `zsynth` and `danzig` show Zig CLAP/VST3 experimentation [19, 20]. | Proof of possibility, not broad commercial maturity. |

Examples must be interpreted carefully: project language does not explain sound quality, CPU use, latency or maintainability by itself. Schwellwerk's differentiator is likely to come from organ-aware modeling, sample scheduling, calibrated acoustics, measurement and user workflow—not from selecting a fashionable language.

## Implications for Schwellwerk

1. **Create a stable engine boundary.** Keep the renderer independent of GUI, plugin SDKs and audio backend types. Define an engine API for lifecycle, bounded command/event submission, output buffers, diagnostics and sample-store access. Rust is well suited to this core, with narrowly scoped FFI if a C++ GUI or plugin adapter requires it.
2. **Separate real-time and control planes.** Audio callback performs bounded work only. A non-real-time coordinator handles organ loading, stream requests, preset persistence, UI updates and slow configuration. Use fixed-capacity queues or preallocated event buffers and define overflow behavior for every queue.
3. **Adopt a documented callback contract.** No allocation, blocking locks, filesystem, logging, decoding, UI calls or unbounded destruction. Test with allocation guards and stress scenarios. Treat lock-free data structures as tools with explicit ownership and reclamation semantics, not magic.
4. **Design sample memory around service tiers.** Support a small-organ resident mode, a larger-organ streaming mode, and clear memory/latency policy. Instrument cache hit rate, prefetch misses, decode cost and callback headroom. Avoid relying on OS page cache as a real-time guarantee.
5. **Choose the UI by prototype.** Build one touch jamb screen in Qt Quick and one in Slint (or egui if Rust-only is decisive); test on the intended real display and across fractional scaling. Include stop toggles, couplers, expression pedal state, piston feedback and a live audio meter.
6. **Standalone before plugins.** Nail the organ's full-screen console, multi-output routing, MIDI setup, sample loading, crash recovery and updates first. Then ship CLAP and VST3 adapters with a constrained, documented plugin mode; evaluate AU as a platform-specific increment.
7. **Use C++ strategically rather than ideologically.** If Qt, JUCE or a needed backend gives a substantial time-to-market advantage, a C++ shell around a Rust engine is viable, but it carries FFI and packaging costs. Conversely, all-Rust should not be pursued at the cost of shipping a worse interface or brittle device support.
8. **Benchmark workload-specific quality.** Establish reproducible tests for voice counts, memory pressure, cold cache, 64/128/256 frame callbacks, 44.1–192 kHz, multiple output channels, and simultaneous user interaction. Track p99/p99.9 callback time, xruns, maximum memory and stream underruns on representative older and new CPUs.
9. **Plan licensing and support early.** Inventory every dependency and plugin SDK. Confirm Qt deployment terms or Slint tier, JUCE commercial/GPL choice if used, VST3 SDK MIT notices, and licenses for codec implementations. Build installers and update/signing workflows on each target OS from the first vertical slice.
10. **Keep the door open.** Use a small C ABI or a well-specified internal boundary for engine/plugin integration; do not split into microservices. Revisit native backend choices and SIMD only from measurements and user hardware evidence.

## Open questions

- What are the primary release platforms and minimum supported OS/hardware? Will Linux be a first-class consumer target or primarily a development/enthusiast target?
- Is a closed-source commercial product, GPL-compatible open source, or dual distribution intended? This determines JUCE and GUI toolkit licensing choices.
- Which audio hosts matter to users (if any), and is plugin mode intended for DAW use, external control, or both?
- What is the initial target for simultaneous pipe voices, output channels, sample-set size, cold-load time, RAM ceiling and acceptable worst-case latency?
- Which sample formats and sample-set licensing arrangements must be supported? Is importing legacy Hauptwerk/GrandOrgue formats a compatibility goal or merely migration tooling?
- What console displays, touch hardware, physical stop controls, MIDI surfaces and accessibility expectations are in scope?
- Does research/prototyping show Qt Quick's deployment/licensing overhead acceptable, or does Slint meet the same polish and accessibility bar?
- Is there a concrete workload where `io_uring` beats a portable worker-pool/cache architecture on the user's Linux systems?
- Which physical/organ-model DSP components need tight control over determinism, and what numerical tolerances are required for cross-CPU reproducibility?

## Sources

1. Steinberg, “VST 3 Now Available Under MIT License” — https://www.steinberg.net/press/2025/vst-3-8/
2. Steinberg VST 3 Developer Portal, “Licensing” — https://steinbergmedia.github.io/vst3_dev_portal/pages/FAQ/Licensing.html
3. JUCE, “Features” — https://juce.com/features
4. JUCE Framework, “LICENSE.md” — https://github.com/juce-framework/JUCE/blob/master/LICENSE.md
5. iPlug2, project repository — https://github.com/iPlug2/iPlug2
6. NIH-plug, project repository — https://github.com/robbert-vdh/nih-plug
7. Rust Standard Library, “std::simd” — https://doc.rust-lang.org/std/simd/index.html
8. Sergey Davidoff, “The state of SIMD in Rust in 2025” — https://shnatsel.medium.com/the-state-of-simd-in-rust-in-2025-32c263e5f53d
9. Linux man-pages, “io_uring(7)” — https://man7.org/linux/man-pages/man7/io_uring.7.html
10. Rusty Pipes, project site — https://rusty-pipes.com/
11. Rusty Pipes, FAQ — https://rusty-pipes.com/faq.html
12. Assembly Line, “Meadowlark: open-source audio production” — https://assemblyline.org/software/meadowlarkdaw/meadowlark
13. Surge XT, project site — https://surge-synthesizer.github.io/
14. Surge Synthesizer, project repository — https://github.com/surge-synthesizer/surge
15. Ardour, “Development” — https://ardour.org/development
16. Zrythm, project repository — https://github.com/zrythm/zrythm
17. Zrythm, release history — https://github.com/zrythm/zrythm/releases
18. Bitwig Studio — https://www.bitwig.com/
19. jrachele, “zsynth” — https://github.com/jrachele/zsynth
20. danzig, “VST3 plugin framework in pure Zig” — https://godofecht.github.io/danzig
21. Symphonia, project repository — https://github.com/pdeljanov/Symphonia
22. PortAudio — https://portaudio.com/
23. miniaudio, project repository — https://github.com/mackron/miniaudio
24. CHOC, project repository — https://github.com/Tracktion/choc
25. Qt, “QML for building beautiful desktop apps” — https://www.qt.io/resources/videos/qml-for-building-beautiful-desktop-apps-dev-des-2021
26. Flutter, “Desktop support” — https://docs.flutter.dev/platform-integration/desktop
27. Vizia, project repository — https://github.com/vizia/vizia
28. Tauri, project repository — https://github.com/tauri-apps/tauri
29. CLAP, project repository — https://github.com/free-audio/clap
