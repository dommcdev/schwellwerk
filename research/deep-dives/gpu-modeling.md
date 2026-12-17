# GPU-Accelerated Physical Modeling for Pipe Organs

## Question

Has anyone built a physically modeled pipe organ that runs on a GPU, and where (if anywhere) does GPU compute genuinely help Schwellwerk?

## Bottom-line finding

**No commercial or open-source whole-organ physical model currently runs live pipe synthesis on a GPU.** Commercial modeled organs (Modartt Organteq / Airteq, Viscount Physis+) run on CPUs or dedicated embedded DSPs. However, every individual computational building block has been demonstrated in academic work:

| Domain | Representative work | Method & hardware | Live organ suitability |
|---|---|---|---|
| Real-time 2D wind instrument wave field | Allen & Raghuvanshi (2015), *Aerophones in Flatland* (Microsoft Research) | 2D finite-difference wave solver at 128 kHz on a commodity GPU coupled to nonlinear reed/lip excitation | Single instrument in 2D; proves GPU wave solvers can run in real time, but does not scale to hundreds of coupled 3D organ pipes |
| Large-scale FDTD instruments & rooms | Bilbao, Webb et al. (2012–2019), *NESS Project* (Edinburgh / EPCC) | GPU/supercomputer FDTD for timpani, nonlinear plates, 3D rooms, and 1D valved brass bores | Key finding: **1D bore models ran faster than real time on a CPU and did not need a GPU**; GPU speedups (7×–80×) mattered for 2D/3D grids |
| Massively parallel 1D waveguides | Skare & Abel (CCRMA, Stanford; surveyed in ACM Computing Surveys `10.1145/3830900`) | CUDA digital waveguides on a GTX 1080 Ti | **229,376 concurrent waveguides in real time** — orders of magnitude above a large organ's 3,000–10,000 pipes on raw throughput |
| Direct aeroacoustic flue-mouth simulation | ISMA 2019 (`pub.dega-akustik.de/ISMA2019/data/articles/000020.pdf`); Gabriel (2020, Rollins College honors thesis) | GPU-accelerated 2D/3D Lattice Boltzmann Method (LBM / FDLBM) of air-jet oscillation and frequency locking at a pipe mouth | Far slower than real time (offline research tools), but directly simulates the labium aeroacoustics that 1D bore models miss |
| GPU audio SDK / FIR convolution | GPU Audio Inc. (2025 SDK announcements, vendor claims) | Batched GPU FIR convolution and block DSP | Unverified independently for arbitrary hard-deadline sampler/voice callbacks; best suited to long partitioned convolution and spatial workloads |

## Why nobody ships a live GPU-modeled pipe organ

As documented in [real-time audio engineering](../24-realtime-audio-engineering.md#L101-L120) and [neural audio](../15-neural-audio.md#L43-L51), the bottleneck for live organ voices is **deadline determinism and latency**, not raw FLOPs:

1. **Non-deterministic OS GPU scheduling:** Desktop GPU schedulers (WDDM, Linux/Wayland compositors, Metal) optimize for 16.7 ms graphics frames, not 1.33 ms (64-sample @ 48 kHz) hard audio deadlines. A single window repaint or compositor spike can cause an audible dropout.
2. **Small-buffer starvation and launch overhead:** 64–128 sample blocks are too small to amortize PCIe host↔device transfers, kernel launches, and synchronization fences unless all voices are batched homogeneously — which breaks down across heterogeneous pipe models, dynamic voice starts/stops, and instant note-on attacks.
3. **1D pipe models already fit comfortably on CPU:** NESS demonstrated that 1D tubular bore models run faster than real time on CPUs, and Schwellwerk's CPU voice engine already renders Friesach at ~64× real time with 32-tap sinc resampling and multichannel NCC release alignment.
4. **The modeling bottleneck is physics accuracy, not FLOPs:** Our audit of [Thibault (2021)](../source-recovery/digital/thibault-2021-tubes.md) showed that even passive 1D viscothermal bore solvers still lack validated real-time flue-jet and beating-reed shallot-contact models. Throwing GPU FLOPs at an unvalidated excitation model still sounds synthetic.

## Where GPU acceleration *does* belong in Schwellwerk

Follow the rule **"GPU offline or batched spatial, pure deterministic SIMD CPU on the live note path"**:

1. **Offline pipe-model parameter fitting & aeroacoustic reference generation (High value):**
   - Run 2D/3D GPU Lattice Boltzmann or FDTD simulations of flue mouths (cut-up, languid, nicking, jet-edge delay) and beating reeds offline, or run GPU-accelerated differentiable DSP / multi-stage parameter estimation against dry pipe recordings (cf. [arXiv:1809.05483](https://arxiv.org/html/1809.05483v2)).
   - Distill the results into compact, deterministic CPU models (waveguides, modal banks, or hybrid attack+parametric sustain voices) verified quantitatively against PCM recordings.
2. **Offline room & case acoustics (High value):**
   - Generate multi-source 3D room impulse responses (FDTD / ray-tracing) and buffet/swell-box diffraction transfer functions offline on GPU, then load them as compact early-reflection + partitioned-convolver / FDN assets at runtime.
3. **Optional live GPU offload for long multi-channel room convolution (Medium value, post-CPU-profiling):**
   - Long partitioned convolution tails (blocks of 512–4096 samples, off the direct note-on critical path) are large, regular FFT/multiply-accumulate workloads with relaxed latency budgets and an easy CPU fallback.
4. **Do not put live note-on attacks or primary voice rendering on a discrete GPU** unless explicitly researched as an optional higher-latency batched backend with a deterministic CPU fallback.

## Sources

- Andrew Allen & Nikunj Raghuvanshi (2015), *Aerophones in Flatland: Interactive Wave Simulation of Wind Instruments*, Microsoft Research ([PDF](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/10/Aerophones.pdf)).
- Stefan Bilbao, Charlotte Desvages, Michele Ducceschi, Brian Hamilton, Reginald Harrison-Harsley, Alberto Torin & Craig J. Webb (2019/2020), *Physical Modeling, Algorithms, and Sound Synthesis: The NESS Project*, Computer Music Journal 43(2–3):15–30 ([DOI 10.1162/COMJ_a_00516](https://doi.org/10.1162/COMJ_a_00516); [EPCC summary](https://www.epcc.ed.ac.uk/whats-happening/articles/ness-next-generation-sound-synthesis-project-bows-out)).
- Travis Skare & Jonathan S. Abel, GPU-accelerated digital waveguides (229,376 real-time waveguides on GTX 1080 Ti), [thesis draft](https://ccrma.stanford.edu/~travissk/skare_thesis_draft.pdf) and *Survey of GPU Acceleration in Acoustics and Audio Signal Processing*, ACM Computing Surveys ([DOI 10.1145/3830900](https://dl.acm.org/doi/10.1145/3830900)).
- ISMA 2019, 2D FDLBM direct aeroacoustic simulation of air-jet instrument synchronization on a GPU cluster ([PDF](https://pub.dega-akustik.de/ISMA2019/data/articles/000020.pdf)).
- Jack D. Gabriel (2020), *Computational analysis of woodwind instruments using the lattice Boltzmann method*, Rollins College Honors Thesis 128 ([URL](https://scholarship.rollins.edu/honors/128)).
- Cross-references: [24-realtime-audio-engineering.md](../24-realtime-audio-engineering.md), [15-neural-audio.md](../15-neural-audio.md), [synthesis-lineage.md](synthesis-lineage.md), [thibault-2021-tubes.md](../source-recovery/digital/thibault-2021-tubes.md).
