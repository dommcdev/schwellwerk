# Neural and Machine-Learning Audio Techniques for Virtual Pipe Organs

## Summary

Machine learning and differentiable signal processing have transformed audio synthesis, reverberation, restoration, and compression, yet most neural audio models remain fundamentally mismatched to the real-time inner loop of a virtual pipe organ (VPO). A symphonic organ routinely sustains **200 to 2,000+ simultaneous pipe voices** (multiple stops plus overlapping release tails), demands **sub-10 ms latency with < 1 ms jitter**, requires **exact phase coherence across ranks and microphone perspectives** for natural acoustic beating, and exposes **steady-state harmonic clarity** from 16 Hz (32' pipes) to 16+ kHz (mixtures and reeds).

As of 2026, empirical benchmarks yield a clear three-way split:

- **Avoid per-voice real-time neural synthesis and neural codecs.** Even the lowest-latency interactive neural synthesizer, BRAVE (2025), requires **RTF = 0.29 per voice** on an Apple M1 Pro CPU via RTNeural [6]—requiring ~58 CPU cores for 200 voices. Neural audio codecs (EnCodec, DAC, Mimi) discard waveform phase, break sample-accurate looping and multi-mic coherence, introduce 10–42 ms framing latency, and cost orders of magnitude more CPU per voice than FLAC/WavPack or NVMe PCM streaming [15–18].
- **Deploy differentiable DSP *trained offline as pure classical DSP*.** Differentiable Feedback Delay Networks (DiffFDN, 2024) and Grouped FDNs (DiffGFDN, 2025) use PyTorch offline to fit colorless, multi-slope, coupled-volume cathedral and swell-box reverberators that run at < 1.5% CPU with zero runtime neural overhead [11–13]. Offline ML parameter estimation likewise automates voicing of physical flue models [7].
- **Concentrate neural ML in offline sample-set authoring and restoration.** Rank-level joint RIR estimation and semi-dry tail separation [14, 20, 23], HVAC/blower denoising, automated attack/chiff/release segmentation, perceptual loop-point optimization, and offline missing-pipe synthesis deliver 10× quality and usability gains without touching the 64-sample audio callback.

---

## Detailed findings

### 1. Real-Time Feasibility on CPU in 2026: The Pipe Organ Polyphony Wall

Any serious assessment of neural audio for Schwellwerk must begin with the hard real-time arithmetic of a pipe organ audio callback, because polyphony scales by two orders of magnitude beyond the solo-instrument benchmarks used in almost all machine-learning audio papers.

#### 1.1 The Per-Voice Compute Budget
Wessel and Wright's classic threshold for intimate musical instrument interaction—re-validated in interactive neural audio synthesis studies by Caspe et al. [6]—places total system latency below **10 ms** and jitter below **±1 ms**. Accounting for MIDI input polling, OS audio driver buffering, and DAC conversion, a playable VPO engine must comfortably run at **64-sample or 128-sample blocks at 48 kHz** (buffer deadlines of **1.33 ms** and **2.67 ms**, respectively).

Consider a mid-to-large organ registration: 20 stops drawn across manuals and pedal, playing an 8-note chord with rapid articulation where 3 seconds of overlapping release tails remain active (typical of wet or semi-wet sample sets, or dry pipes with unmerged release transients). That yields **160 sustained voices + 300–600 releasing voices ≈ 500 concurrent voices** (full tutti in Hauptwerk or GrandOrgue routinely peaks at 1,000–2,500 voices).

Assuming a modern 8-performance-core desktop CPU (e.g., Apple M3/M4 or AMD Zen 5 / Intel Core Ultra) operating at a 128-sample (2.67 ms) buffer with a 50% real-time safety margin (to prevent xruns from OS preemption and cache contention):

$$\text{Total core-time per block} = 8 \times 2.67\text{ ms} \times 0.50 \approx 10.67\text{ ms}$$

$$\text{Budget per voice (500 voices)} \approx \frac{10.67\text{ ms}}{500} \approx \mathbf{21.3\,\mu\text{s/block}} \approx \mathbf{166\text{ ns/sample}}$$

In terms of Real-Time Factor ($\text{RTF} = t_{\text{compute}} / t_{\text{audio}}$ on a single core):
- One core must sustain ~60–100+ voices simultaneously, requiring **per-voice $\text{RTF} \le 0.008$** (at least **125× faster than real time on a single core** at small 64–128 sample blocks, with *zero* heap allocations and *zero* algorithmic look-ahead).
- By contrast, a SIMD-optimized sample playback voice (linear/cubic/sinc interpolation + biquad swell filter + gain ramp) executes in roughly **50–150 CPU cycles per sample** (~10–40 ns/sample, $\text{RTF} \approx 0.0005\text{–}0.002$), leaving generous headroom for multi-channel spatialization and convolution or FDN reverberation.

#### 1.2 Real-Time Neural Inference Runtimes on CPU
Three classes of inference engines dominate real-time audio deployment in 2025–2026:

1. **RTNeural (Chowdhury, 2021) [28]:** A C++ library engineered specifically for hard real-time audio callbacks—zero dynamic allocations, lock-free execution, compile-time unrolled layer templates, and SIMD backends (Eigen, xsimd/AVX/NEON). RTNeural excels on tiny sample-by-sample or small-block stateful models (e.g., 16–40 unit LSTMs/GRUs or compact WaveNets used in guitar amp modelers like ChowCentaur and Neural Amp Modeler). Even so, a single lightweight neural amp model (e.g., NAM A2-Lite / small RTNeural LSTM) consumes **1.5% to 4% of a CPU core** ($\text{RTF} \approx 0.015\text{–}0.04$), and a full-quality NAM WaveNet consumes **5% to 20% of a core**. That works for 1–4 guitar tracks in a DAW, or for **1–8 global bus effects** in Schwellwerk, but fails by an order of magnitude at 500 voices.
2. **ANIRA (Ackva & Schulz, 2025) [29]:** A cross-platform C++ architecture wrapping **ONNX Runtime**, **LibTorch**, and **TensorFlow Lite** for audio plugins. Critically, Ackva & Schulz empirically confirm that **all three general-purpose inference engines exhibit real-time deadline violations** (from memory management, thread-pool wakeups, and warm-up spikes), forcing ANIRA to decouple inference from the audio callback into a static worker thread pool—at the cost of mandatory ring-buffer latency equal to at least one inference frame. Their benchmarks show ONNX Runtime is fastest for stateless CNNs while LibTorch leads for stateful RNNs, yet initial inferences exhibit elevated latency spikes [29].
3. **Platform-Specific Graph Compilers (e.g., Apple BNNSGraph, XNNPACK):** On Apple Silicon, ahead-of-time compiled graphs reduce tail-latency jitter compared to generic runtimes, while on mobile/ARM CPUs XNNPACK struggles severely with transposed convolutions (deconvolutions), as highlighted by Wu et al. in 2026 [18].

#### 1.3 Why Discrete GPUs Do Not Rescue Real-Time Audio Callbacks
A recurring temptation is to offload 500 neural voices to a discrete GPU, where matrix-multiply throughput is massive. In practice, discrete GPUs clash with hard real-time audio for four structural reasons:
- **PCIe DMA and driver synchronization latency:** Copying 64–128 sample audio buffers from host RAM to VRAM, launching kernels, synchronizing completion, and reading back across PCIe typically consumes **1–4 ms of round-trip overhead**—often exceeding the entire audio callback deadline before any math runs.
- **Non-deterministic scheduling:** OS GPU schedulers (WDDM on Windows, compositor preemption on macOS/Linux) optimize for frame throughput (16.7 ms @ 60 Hz) rather than hard 1.3 ms audio deadlines; a single desktop window repaint can trigger an audible dropout.
- **Batch-size starvation:** 64–128 samples is far too small to saturate thousands of GPU streaming multiprocessors unless voices are batched across *all* active pipes into a single homogeneous tensor—which breaks down when pipes use heterogeneous models or variable-rate excitation, and still incurs host-device round trips.
- **Unified Memory Caveat:** Apple Silicon (M1–M4) and AMD APUs eliminate PCIe copies via unified memory, making Metal/MPS or ANE offload marginally more viable for *larger* block sizes (256–512 samples) or background tasks, but still unsuitable as a portable cross-platform dependency for Schwellwerk's core voice engine.

| Execution Tier | Example Architecture | Typical Single-Core RTF (44.1/48 kHz, small block) | Algorithmic Latency | Practical Polyphony on 8-Core CPU | Fit for Schwellwerk |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Classical DSP / Sample Voice** | Lossless PCM + sinc + biquad | ~0.0005–0.002 | 0 ms | 1,000–4,000+ | **Core engine** |
| **DiffFDN / DiffGFDN (Runtime)** | Pure DSP delay/filter network (offline-trained) [12, 13] | ~0.002–0.015 (per room bus) | 0 ms | 1–16 spatial buses | **Excellent (global bus)** |
| **Tiny RTNeural Bus Effect** | Small GRU/TCN via RTNeural [28] | ~0.015–0.05 | 0 ms | 1–8 bus instances | **Viable (bus only)** |
| **DWTS (Differentiable Wavetable)** | 10–20 learned single-cycle tables + noise [3] | ~0.002–0.01 (DSP playback) | 0–5 ms (ctrl rate) | 200–800 (if control is pre-baked/lightweight) | **Niche / hybrid only** |
| **BRAVE (Low-latency RAVE)** | Causal PQMF VAE via RTNeural [6] | **0.29** (M1 Pro) | < 10 ms (~3 ms jitter) | 2–10 voices | **Impractical per voice** |
| **RAVE (Standard)** | 16-band PQMF VAE [5, 6] | ~0.05 (batched), high jitter | **> 105 ms** (92.9 ms buf + 12 ms PQMF) | Unplayable live | **Impractical** |
| **Vocos (24 kHz)** | ConvNeXt + iSTFT [27] | ~0.006 (multi-core server, batched) | STFT window + non-causal context | Fails at causal 48 kHz small-block | **Offline only** |
| **HiFi-GAN / BigVGAN (24 kHz)** | Time-domain transposed-conv GAN [24, 25, 27] | **0.17** (HiFi-GAN) / **2.50** (BigVGAN) | Causal possible, heavy compute | 0–4 voices | **Offline only** |
| **Neural Codecs (EnCodec / DAC / Mimi)** | RVQ-GAN / Hybrid Transformer [15–18] | Heavy CNN/deconv on CPU | 10–80 ms | 1–8 streams | **Wrong tool for VPO** |

---

### 2. DDSP (Differentiable Digital Signal Processing) and Polyphonic Variants

#### 2.1 Core Harmonic-Plus-Noise Paradigm
Introduced by Engel et al. (ICLR 2020) [1], DDSP embeds classical signal processing oscillators and filters directly into an automatic differentiation graph so neural encoders/decoders predict slowly varying DSP control trajectories (e.g., at 50–250 Hz frame rates) instead of raw 48 kHz audio samples. The canonical DDSP synthesizer sums:
1. An **additive harmonic bank** of $K$ sinusoids at integer multiples $k f_0(t)$ with time-varying amplitudes $a_k(t)$, and
2. A **filtered white-noise generator** shaped by time-varying FIR/STFT magnitude envelopes (capturing breath, bow friction, or—for organ pipes—wind turbulence and chiff) [1, 2].

Because the harmonic-plus-noise decomposition aligns closely with steady-state organ flue acoustics (integer harmonics locked by the self-oscillating jet-resonator system plus broadband mouth/foot turbulence), DDSP is superficially very attractive for pipe organs.

#### 2.2 Critical Limitations for Pipe Organs
A closer acoustic and computational inspection reveals four serious flaws in vanilla DDSP for pipe organs:

1. **Attack transients and chiff are poorly captured by slow frame rates.** Organ pipe speech involves rapid, pitch-unstable aerodynamic events over 15–150 ms: initial foot-pressure ramp, edge-tone/vortex shedding, transient inharmonic partials (e.g., strong 2nd/3rd partial overshoot in principals, transient quint/octave precursors in flutes), and non-stationary broadband chiff. Standard DDSP operates at 4–20 ms control frames (50–250 Hz) with strictly harmonic integer multiples $k f_0(t)$, which smears sharp labial/reed transients and cannot represent temporary inharmonic mode lock-in without specialized transient sub-modules [2].
2. **Additive sinusoidal bank cost scales poorly at 32'–16' pitches.** A 16' Principal or Trombone at C1 (32.7 Hz) or 32' Contra Bombarde at C0 (16.35 Hz) has audible harmonic energy extending above 4–8 kHz—requiring **150 to 500+ individual partials per voice** to avoid sterile low-pass dullness. Evaluating 300 sine oscillators per sample across 500 voices ($1.5 \times 10^5$ oscillators/sample) is far more expensive than reading a pre-recorded PCM sample (or even a mipmapped wavetable), and the neural decoder predicting those 300 time-varying amplitudes adds further per-voice overhead.
3. **Lack of inter-pipe phase and acoustic coupling.** DDSP typically trains against multi-scale STFT magnitude loss, discarding absolute phase. While fine for solo monophonic violin timbre transfer, organ reeds and mixtures depend on sharp waveform crest factors (phase alignment across partials); randomizing harmonic phase turns a crisp French Trompette into a buzzy, hollow wash.
4. **Control-network cost vs. deterministic playback.** In a pipe organ, once a key is pressed (and absent continuous wind-pressure droop or tracker-touch expression), a pipe's steady-state evolution is largely deterministic (with subtle wind turbulence). Running a recurrent neural network (GRU/MLP) on every active voice just to output mostly constant harmonic amplitudes wastes 95% of its FLOPs.

#### 2.3 Relevant Extensions: DDSP-Piano and Differentiable Wavetable Synthesis (DWTS)
Two DDSP derivatives are directly informative for Schwellwerk:

- **DDSP-Piano (Renault, Mignot & Roebel, DAFx 2022 / JAES 2023) [4]:** The closest published polyphonic keyboard instrument built with DDSP. Rather than a black-box generator, DDSP-Piano embeds explicit instrument priors: per-note inharmonicity coefficients, trichord/detuning models, separate harmonic + transient + noise branches, and shared sympathetic/reverb post-processing conditioned on MIDI note and velocity. The crucial lesson for Schwellwerk is *where* neural complexity lives: note-level parameters are inferred cheaply at note-on/frame rate, while audio rendering relies on structured DSP priors.
- **Differentiable Wavetable Synthesis (DWTS; Shan et al., 2021) [3]:** Replaces expensive 100-oscillator additive banks with a learned dictionary of **10 to 20 single-cycle wavetables** interpolated via phase accumulators and time-varying mixing weights, trained end-to-end from just seconds of audio. For an organ pipe, DWTS drastically reduces per-voice rendering cost compared to additive DDSP, preserves harmonic phase relationships (crucial for reeds!), and supports smooth morphing across wind-pressure or swell-expression states. However, DWTS still requires a separate attack-transient mechanism (e.g., sampled attack splices or physical jet onset) because single-cycle wavetables cannot represent non-periodic chiff.

---

### 3. RAVE and BRAVE: Neural Audio Autoencoders

#### 3.1 RAVE Architecture and Latency Reality
**RAVE** (Realtime Audio Variational autoEncoder; Caillon & Esling, 2021) [5] achieved landmark status by combining a 16-band **Pseudo-Quadrature Mirror Filter (PQMF)** bank with a two-stage training protocol (representation learning followed by adversarial GAN fine-tuning) to synthesize 48 kHz audio **20× faster than real time on a laptop CPU** in offline/chunked streaming.

However, throughput ($20\times$ real time) is *not* low-latency playability. Caspe et al. (2025) performed a rigorous architectural latency dissection of RAVE at 44.1 kHz [6] and exposed three stacked latency sources:
1. **Buffering delay:** Two audio blocks of 2,048 samples = **4,096 samples (92.9 ms)**.
2. **PQMF representation delay:** 16-band polyphase FIR filters with 100 dB inter-band attenuation add **512 samples (12.0 ms)** across analysis/synthesis.
3. **Cumulative non-causal delay:** Non-causal convolutions adapted for streaming accumulate additional look-ahead delay, pushing real-world RAVE latency well past **105–150 ms**—completely unplayable for a keyboardist.

#### 3.2 BRAVE (2025) and the Polyphony Verdict
To make RAVE usable for intimate live instruments, Caspe et al. introduced **BRAVE** (*Bravely Realtime Audio Variational autoEncoder*, 2025) [6], redesigning the compression ratio, causal receptive field, and runtime deployment (porting to RTNeural) to hit **< 10 ms total latency with ~3 ms jitter** on an Apple M1 Pro CPU.

Their Table V benchmark [6] is decisive for Schwellwerk:
- With LibTorch at minimal block size, BRAVE runs at **RTF = 1.18** (slower than real time!), only dropping to 0.65 / 0.37 / 0.10 at progressively larger, higher-latency block sizes.
- Ported to **RTNeural**, BRAVE achieves a constant **RTF = 0.29** across block sizes on an M1 Pro CPU [6].

In other words, **one monophonic voice of BRAVE consumes 29% of a high-performance Apple Silicon core**, and even then it is a timbre-transfer autoencoder trained on broad textural corpora rather than a phase-accurate, pitch-locked pipe synthesizer. Scaling RAVE/BRAVE to 100+ organ voices is mathematically impossible on 2026 consumer CPUs, and RAVE's latent space lacks the exact cent-level pitch stability, historic temperament control, and micro-voicing precision organists require.

---

### 4. Neural Waveguides and Differentiable Physical Models Fitted to Recordings

Physical modeling of pipe organs—exemplified commercially by pure aeroacoustic models like **Modartt Organteq 2** [30] and **Viscount Physis**—offers compelling advantages over pure sampling: megabyte-scale footprints instead of 50+ GB, continuous wind-pressure and tracker-touch interaction, zero looping artifacts, and authentic acoustic coupling. The bottleneck is **voicing/parameter estimation**: a realistic flue or reed waveguide has dozens of nonlinear, strongly coupled physical parameters (jet delay, flue-to-labium distance, bore reflection poles, mouth radiation impedance, vortex noise gain, pressure rise time) that are extraordinarily hard to hand-tune to a historic Schnitger or Cavaillé-Coll rank.

#### 4.1 Direct Precedent on Pipe Organs: Gabrielli et al. (2018)
The single most directly relevant ML-for-pipe-organs paper in the literature is **Gabrielli, Tomassetti, Squartini, Zinato, and Guaiana (2018)** [7] (originating in collaboration with Viscount's Physis organ research). They tackled automated sound matching for a commercial **flue-pipe digital waveguide physical model** composed of a wind-jet exciter, a digital waveguide bore resonator, and a jet-modulated air-noise source.

Their key engineering findings remain directly applicable in 2026:
- **Neural networks make great *initializers*, not standalone end-to-end replacements:** A CNN/MLP trained on synthetic parameter-to-audio pairs maps measured pipe audio features (attack/sustain envelopes and spectral features) to an initial estimate of the physical model's dozens of micro-parameters.
- **Multi-stage refinement is essential:** Because flue-pipe waveguides exhibit chaotic bifurcations (mode hops, overblowing, non-speech regions where slight parameter shifts silence the pipe), pure neural regression frequently lands near unstable boundaries. Adding a second-stage **stochastic optimization driven by psychoacoustic cost functions** substantially improves timbre match and guarantees physical stability while slashing manual voicing labor [7].
- **Dataset sampling matters:** Uniform random vs. regular-grid parameter sampling strongly affects coverage of stable vs. unstable regimes around bifurcations [7].

#### 4.2 Differentiable Waveguides and Differentiable Modal Synthesis (2024–2026)
A comprehensive 2026 retrospective by **Tablas de Paula, Julius O. Smith, Vesa Välimäki, and Joshua D. Reiss** (*Four Decades of Digital Waveguides*, arXiv:2604.12878) [8] surveys how classical digital waveguides are increasingly combined with neural and differentiable optimization. At the same time, the DDSP literature [2] documents why **backpropagating directly through nonlinear recursive digital waveguides** (like a flue jet-labium or beating-reed feedback loop) remains notoriously hard:
- Long feedback loops require Backpropagation Through Time (BPTT) across tens of thousands of samples, causing **exploding/vanishing gradients**.
- Discontinuous bifurcations (threshold of oscillation, overblowing from $f_0$ to $2f_0$, reed beating against the shallot) create non-smooth loss landscapes with flat or chaotic gradient regions.

Recent 2024–2026 breakthroughs are attacking this stability problem from the modal/ODE side:
- **Differentiable Modal Synthesis (Lee et al., 2024) [9]:** Embeds modal PDE physics into a differentiable graph to simulate nonlinear string vibration and sound from physical parameters.
- **Stable Differentiable Modal Synthesis (Zheleznov, Bilbao, Wright & King, 2026) [10]:** Uses **Scalar Auxiliary Variable (SAV)** numerical integrators to construct *provably stable, explicit* differentiable solvers for coupled nonlinear modal ODEs, bridging neural ODEs and physical modeling without numerical blow-up during gradient descent.

#### 4.3 Critical Assessment for Schwellwerk
In 2026, **differentiable physical modeling of a full flue or reed pipe directly from recordings is not yet a turnkey replacement for high-resolution sampling**—especially for the subtle historic individuality of 61 distinct hand-voiced pipes in a real church. Pure physical models like Organteq still face skepticism from classical organists on complex reeds, chiff realism, and chorus "bloom" compared to flagship Hauptwerk sample sets.

However, the **Gabrielli et al. paradigm—offline ML parameter fitting to a lightweight classical waveguide/modal model** [7]—is immediately practical for three targeted Schwellwerk features:
1. **Physics-based secondary/companion engine or missing-pipe synthesis:** Fitting a lightweight waveguide/modal model to neighboring recorded pipes to extrapolate missing compass extensions (e.g., extending a historic 45-note manual to 61 notes) or ultra-low-RAM mobile/laptop modes.
2. **Neural-calibrated dynamic modulation layer on top of samples:** Fitting small differentiable aeroacoustic response curves (wind-pressure droop → pitch + brightness + attack-time shift) from multi-pressure pipe measurements, executed at runtime as cheap deterministic DSP.
3. **Automated voicing-analysis tools:** Inverting pipe recordings into interpretable physical descriptors (harmonic roll-off, chiff noise ratio, odd/even balance, formant peak) to drive intelligent organ voicing UIs.

---

### 5. Differentiable Reverb and Feedback Delay Networks (DiffFDN / DiffGFDN)

If there is one area where neural/differentiable audio research from 2021–2026 is **unambiguously ready to make Schwellwerk 10× better than Hauptwerk and GrandOrgue**, it is **differentiable artificial reverberation**.

#### 5.1 Why Current VPO Reverb Architecture Is Broken
Virtual pipe organs face an ugly architectural trade-off:
- **Wet sample sets** bake the church acoustics into every pipe sample. This gives realistic multi-location acoustic bloom (each pipe sits at a slightly different spot in the case), but balloons sample sets to 40–120 GB of RAM, forces 1,000+ active voices just to play release tails, locks the player into one fixed room/listener distance, and sounds terrible inside an actual church sanctuary.
- **Dry sample sets + static convolution reverb** (the standard Hauptwerk/GrandOrgue workaround) save RAM and allow room swapping, but suffer from two severe limitations:
  1. **Static, single-point acoustics:** Real pipe organs radiate from dozens of spatially separated windchests (Rückpositiv behind the player, Hauptwerk high in front, Swell enclosed inside a louvered chamber—itself a coupled acoustic volume!). Convolving every division through one stereo IR collapses spatial separation and fails to model how opening/closing swell shutters changes the *coupling* between the swell box and the nave.
  2. **Convolution CPU/RAM cost for multi-bus true-stereo cathedral IRs:** Running 6–12 independent true-stereo (4-channel matrix) 6-second cathedral IRs via partitioned FFT convolution for each division/perspective consumes heavy memory bandwidth and CPU, and still cannot dynamically morph listener distance, swell-box coupling, or decay time smoothly without artifacts.

#### 5.2 The Differentiable FDN Breakthrough (2021–2025)
Feedback Delay Networks (FDNs) are the gold standard for lightweight algorithmic reverb, but traditionally suffered from metallic **spectral coloration** (especially with small delay counts $N=4\text{–}16$) and required months of expert manual tuning to approximate real halls. Recent work has solved both problems using PyTorch automatic differentiation *offline*:

1. **Differentiable Artificial Reverberation (Lee, Choi & Lee, 2021) [11]:** Showed how to differentiate through IIR filters and FDN structures (using the Frequency Sampling Method) to match target RIRs end-to-end.
2. **Optimizing Tiny Colorless FDNs (Dal Santo, Prawda, Schlecht & Välimäki, DAFx 2023 / arXiv 2024) [12]:** Demonstrates that optimizing the orthogonal/scattering feedback matrix and input/output gains of a differentiable FDN with a combined **spectral flatness loss** (narrowing modal excitation variance) and **temporal density/sparsity loss** produces perceptually **colorless, smooth reverberation with as few as 4 to 8 delay lines**, paired with differentiable parametric attenuation filters for exact frequency-dependent $T_{60}(f)$ control [12].
3. **Differentiable Grouped FDNs for Coupled Volume Acoustics (Das, Dal Santo, Schlecht, Välimäki & Cvetković, 2025) [13]:** Directly models **coupled acoustic volumes** exhibiting **multi-slope energy decay curves**—precisely the physics of a Gothic cathedral (chancel + nave + side aisles + transepts) and an enclosed **swell box coupled to a main sanctuary**! DiffGFDNs run parallel octave-band grouped FDNs whose parameters are trained offline on a sparse set of measured RIRs, then **smoothly interpolate to unmeasured source/listener positions in real time** with **an order of magnitude fewer FLOPs per sample** than Common Slopes (CS) convolution renderers while achieving superior Energy Decay Relief (EDR) accuracy [13].
4. **FiNS (Steinmetz, Ithapu & Calamia, 2021) [14]:** Estimates a structured time-domain RIR (direct sound + discrete early reflections + decaying filtered-noise late tail) directly from reverberant audio, providing an offline bridge to capture a church's acoustic signature even when sweep-sine RIR measurements were never taken.

#### 5.3 Why This Is a Killer Feature for Schwellwerk
Crucially, **zero neural network code runs at audio time**. Differentiable programming is used *offline* (or during room-preset import) to fit a compact set of delay lengths, orthogonal scattering matrices, coupling gains, and biquad attenuation filters to measured church RIRs. At runtime in Schwellwerk:
- **Hybrid Early-Reflection + DiffGFDN Late-Tail Engine:** Render division-specific early reflections (short 40–100 ms FIR/image-source taps capturing organ case height, Rückpositiv proximity, and swell-box radiation) feeding into a shared **multi-input DiffGFDN** representing the coupled volumes of the swell chamber and cathedral nave.
- **Cost:** Running even a 16-line or grouped multi-band DiffGFDN at 48 kHz costs roughly **0.2–1.5% of a single CPU core**—zero look-ahead latency, zero memory pressure, smooth real-time parameter morphing (virtual seat position, reverberation time scaling, swell-shutter acoustic coupling), and natural multi-slope cathedral decay.

---

### 6. Neural Audio Codecs for Sample-Set Compression: Why They Fail for VPOs

Modern VPO sample sets are notoriously huge (20–120 GB uncompressed PCM; 10–60 GB lossless FLAC/WavPack). With neural audio codecs like **EnCodec** (Défossez et al., 2022) [15] and **Descript Audio Codec (DAC)** (Kumar et al., 2023) [16] achieving ~90× compression of 44.1 kHz audio down to **8 kbps** (vs. ~700–900 kbps for stereo FLAC), it is tempting to ask: *could Schwellwerk shrink a 60 GB organ to 700 MB using a neural codec?*

**The answer in 2026 is an emphatic NO for real-time playback—and even dubious for distribution.** Five hard technical blockers disqualify neural codecs for VPO sample sets:

1. **Catastrophic loss of phase accuracy and multi-mic coherence:** EnCodec and DAC are **RVQ-GANs** trained with multi-scale spectrogram and adversarial losses [15, 16]. They synthesize *perceptually plausible* waveforms, not phase-accurate reconstructions. In a pipe organ:
   - Multi-perspective sample sets (Close + Diffuse + Rear microphones) rely on **sub-sample inter-channel phase coherence**; independent or lossy phase reconstruction causes comb-filtering, stereo image collapse, and phasey phasing artifacts when mixing perspectives.
   - Drawing two 8' ranks together (or a Principal 8' + Octave 4' + Mixture) produces acoustic beating and phase locking; neural codec reconstruction jitter introduces subtle pitch/phase smearing that destroys the glassy clarity of organ pleno.
   - Adversarial decoders hallucinate subtle high-frequency noise ("GAN fizz") that becomes glaringly audible when 100 pipes are summed linearly (uncorrelated codec noise adds +20 dB across 100 voices!).
2. **Impossible random access, sample-accurate looping, and release-tail crossfading:** A VPO sampler must jump instantaneously into multiple release samples (short/medium/long staccato alignment) and loop seamlessly across arbitrary zero-crossings / phase-aligned loop markers (often 3–8 loop regions per pipe). Neural codecs operate on **coarse discrete token frames** (e.g., 75 Hz in EnCodec = 13.3 ms/frame; 86.1 Hz in DAC = 11.6 ms/frame; 12.5 Hz / 80 ms frames in Mimi) with deep convolutional receptive fields spanning tens to hundreds of milliseconds [6, 15, 16, 18]. You cannot seek to sample #48,312 or wrap a loop point without decoder state discontinuities and audible clicks.
3. **Unacceptable per-voice CPU decode cost and latency:** While GPU decoding RTF for EnCodec/DAC is tiny (~0.002–0.004 on an A100), **CPU decoding** of convolutional/transposed-conv RVQ decoders is brutally expensive. Even low-latency streaming codecs like **AudioDec** (Wu et al., 2023) require **< 10 ms CPU latency for a *single* mono stream** [17], and **Mimi** exhibited **42.1 ms** on-device CPU latency before **T-Mimi** (Wu et al., 2026) replaced its deconvolutions with a transformer decoder to reach **4.4 ms** [18]—still for *one* speech stream, nowhere near 500 concurrent 48 kHz polyphonic voices.
4. **Even offline decode-at-load-time is a bad trade:** One might propose storing samples as DAC tokens on disk (saving download bandwidth) and decoding them to PCM in RAM when loading the organ. Even then, decoding 4,000 pipes × 10 seconds = 11+ hours of stereo 48 kHz audio through DAC on a user's CPU would take minutes to hours on first load, and still permanently bake lossy GAN artifacts and broken multi-mic phase into RAM—whereas standard **FLAC / WavPack** (or **Opus at 128–192 kbps** for a genuinely lightweight lossy preview tier) decodes orders of magnitude faster with vastly higher musical transparency and native sample-accurate framing.
5. **Storage is cheap in 2026; RAM and CPU are the real constraints:** A 1 TB NVMe SSD costs under $60 and reads at 5,000+ MB/s. What hurts Hauptwerk/GrandOrgue users is **RAM consumption** (loading entire wet samples into RAM) and **load times**—problems best solved by **NVMe direct-from-disk streaming** (caching only the first ~50–100 ms of attacks + release headers in RAM) combined with **fast lossless compression** (WavPack, FLAC, or SIMD-friendly adaptive DPCM / Kontakt-style NCW), *not* lossy neural codecs.

---

### 7. Neural Vocoders (HiFi-GAN, BigVGAN, SiFi-GAN, Vocos)

Neural vocoders invert acoustic representations (mel-spectrograms, $f_0$, or codec latents) into raw waveforms. Four landmark architectures define the 2020–2026 state of the art:

- **HiFi-GAN (Kong, Kim & Bae, 2020) [24]:** Parallel multi-receptive-field transposed-convolution GAN; fast on GPU (495×RT) and small variants run faster than real time on CPU (13.4×RT for small V2 at 22.05 kHz; **5.84×RT** for 14M-param V1 at 24 kHz in Vocos's standardized benchmark [27]). Prone to metallic high-frequency artifacts and poor pitch extrapolation on unseen instruments.
- **BigVGAN (Lee et al., ICLR 2023) [25]:** Scales up to 112M parameters with **Snake periodic activations** and anti-aliased multi-periodicity (AMP) blocks, achieving strong zero-shot generalization to singing and instrumental music. However, its computational cost on CPU is prohibitive: even the 14M-parameter base model runs at just **0.40×RT on CPU** (2.5× *slower* than real time!) [27].
- **SiFi-GAN (Yoneyama, Wu & Toda, ICASSP 2023) [26]:** Adds an explicit source-filter $f_0$ excitation network to HiFi-GAN, dramatically improving pitch controllability and harmonic fidelity for singing voices while keeping HiFi-GAN-class speed.
- **Vocos (Siuzdak, ICLR 2024) [27]:** Eliminates expensive time-domain transposed convolutions entirely, using ConvNeXt blocks at frame rate to predict complex Fourier coefficients reconstructed via a single **iSTFT**. On standardized 24 kHz CPU benchmarks, Vocos (13.5M params) hits **169.63×RT**—roughly **29× faster than HiFi-GAN (5.84×RT)** and **424× faster than BigVGAN (0.40×RT)** [27]—while matching or beating them in perceptual quality.

#### Critical Verdict for Pipe Organs
Despite Vocos's impressive 169×RT batched CPU throughput at 24 kHz, neural vocoders are **not viable for real-time per-voice organ synthesis**:
1. **Throughput ≠ low-latency single-frame streaming:** Vocos's ConvNeXt backbone uses non-causal frame context and STFT/iSTFT overlap-add framing; running causal 48 kHz stereo at 64–128 sample blocks across 500 voices still overwhelms CPU caches and introduces framing latency.
2. **Sample-rate & upper-partial fidelity:** Most vocoders are trained and benchmarked at 22.05–24 kHz (Nyquist 11–12 kHz). Pipe organs have rich energy up to 18–20 kHz (sharp metal reeds, Cymbale/Scharff mixtures, chiff turbulence); mel-spectrogram compression throws away fine harmonic/phase resolution needed for clean beating between closely tuned ranks (e.g., Voix Céleste or Unda Maris beating at 1–3 Hz).
3. **Where vocoders *can* help offline:** In an offline sample-set authoring tool, a pitch-controllable vocoder (SiFi-GAN-style or BigVGAN-48kHz) or DDSP+vocoder hybrid can assist in **pitch-shifting/extrapolating missing or damaged pipes** (e.g., synthesizing a broken C#2 pipe from neighboring C2 and D2 recordings) or **inpainting short recording glitches** (coughs, traffic rumble, blower hum) where human review verifies the output before baking to lossless PCM.

---

### 8. Neural Source Separation and Dereverberation: Drying Up Wet Organ Samples

A holy grail for the VPO community is taking legacy **wet** pipe organ sample sets (recorded in reverberant churches where natural acoustics are permanently baked into every sample) and **drying them up**—separating the anechoic/close pipe sound from the room impulse response so the user can place the organ in any acoustic space (or play it dry in a real church).

#### 8.1 Why Pipe Organ Dereverberation Is Uniquely Hard
Standard dereverberation benchmarks target **speech**, which has rapid amplitude modulations, unvoiced consonants, and short syllables. Classical statistical methods like **WPE (Weighted Prediction Error)** exploit the low long-term linear predictability of speech to cancel late reverberation.

On a pipe organ, **WPE's core assumption completely breaks down**:
- A held organ note is an almost perfectly periodic, stationary harmonic signal lasting seconds. WPE cannot distinguish the pipe's sustained steady-state harmonics from the room's late reverberant tail at those exact same frequencies, so it **aggressively attenuates the sustained pipe tone itself**, leaving hollow spectral notches and "musical noise" pumping.
- Even worse, **direct sound and early reflections overlap inside the pipe's 30–150 ms attack transient (chiff)**; stripping early reflections naïvely alters the perceived voicing and mouth radiation of the pipe.

#### 8.2 State of the Art in Neural Dereverberation and Separation (2022–2025)
Recent ML advances dramatically outperform WPE, though important caveats remain for organs:

- **SGMSE+ (Richter et al., 2022) [19]:** Score-based diffusion models operating in the complex STFT domain that formulate dereverberation as reverse stochastic differential equations (SDEs) starting from the reverberant mixture. Produces markedly cleaner, less artifacted audio than discriminative U-Nets, though trained primarily on speech and computationally slow (dozens of reverse diffusion steps—strictly offline).
- **BUDDy (Moliner, Lemercier, Welker, Gerkmann & Välimäki, IWAENC 2024 / IEEE TASLP) [20]:** An **unsupervised blind joint dereverberation and RIR estimation** method using Bayesian diffusion posterior sampling. Crucially, BUDDy does **not** require paired wet/dry training data for a specific room; it couples an unconditional clean-audio diffusion prior with a parametric subband exponential-decay reverberation operator, iteratively recovering *both* the dry signal and the room's decay profile [20].
- **ReverbFX (Richter, Svajda & Gerkmann, 2025) [21]:** Demonstrates for singing voice (which shares sustained harmonic notes with organ pipes!) that neural dereverberation suffers massive domain shift when the training RIR distribution mismatches the target reverb—highlighting that speech/small-room models will fail on 4–7 second Gothic cathedral acoustics unless explicitly trained on long cathedral RIRs and sustained harmonic sources.
- **Music Source Separation — HT Demucs (Rouard et al., 2022) [22] and Mel-Band RoFormer (Wang, Lu & Won, 2023) [23]:** Hierarchical multi-band Transformers with Rotary Position Embeddings (Mel-Band RoFormer) represent the 2024–2026 state of the art for high-resolution spectral masking in music separation (vocals, drums, bass, reverb/dry stem separation in community checkpoints). Their fine mel-band resolution handles dense harmonic polyphony far better than older U-Nets.

#### 8.3 The Organ-Specific Advantage: Rank-Level Joint Deconvolution
Here is a crucial insight missed by generic audio ML papers: **a VPO sample set is NOT a single blind clip—it is 61+ isolated chromatic notes plus explicit release tails recorded in the *exact same room*!**

Look at the information structure of a wet organ sample set:
1. Every sample ends with a **pure release tail** (key released → pipe stops speaking within ~20–60 ms → the remaining 3–7 seconds are *pure room decay* excited by that exact pipe's harmonic spectrum at that exact chest location!).
2. Across 61 pipes in a rank (covering 5 octaves), those 61 release tails densely probe the room's frequency-dependent decay profile $T_{60}(f)$, modal density, and spatial coloration across the entire audible spectrum.
3. Therefore, instead of running a generic single-clip speech dereverberator blindly on each note (which risks hallucinating different pipe timbres per note and breaking rank uniformity), Schwellwerk's **offline sample-set conditioning pipeline** can:
   - **Step 1 (Room Identification):** Fit a shared differentiable parametric RIR / DiffGFDN model (or structured FiNS/subband decay model [13, 14]) jointly across all 61 release tails of a division—recovering the exact room decay curve and early-reflection structure with high statistical certainty.
   - **Step 2 (Physics-Constrained Dereverberation):** Perform regularized deconvolution / neural-prior-assisted drying (inspired by BUDDy's joint physical-operator + generative-prior loop [20], or a Mel-Band RoFormer [23] fine-tuned on synthetic wet/dry organ pipes convolved with real cathedral RIRs) constrained by the **shared division RIR** so that rank timbre stays consistent from C2 to C7.
   - **Step 3 (Realistic Expectations):** Even with rank-level joint estimation, **100% surgical "true anechoic" recovery from a heavily wet distant-mic cathedral recording is physically ill-posed** (diffuse late reverb erases fine mouth-radiation phase and SNR below the reverberation radius). What *is* realistically achievable is **semi-dry / adjustable-wetness conversion**: cleanly separating the late diffuse tail (for replacement by Schwellwerk's DiffGFDN or convolution reverb), attenuating mid-tail muddiness by 10–18 dB without harming sustained harmonics, and denoising blower/HVAC/traffic artifacts.

---

### 9. ML-Assisted Sample-Set Authoring & Organ Intelligence (High-ROI Offline Tasks)

Beyond synthesis and dereverberation, organ sample-set creation in Hauptwerk and GrandOrgue is notoriously manual, error-prone, and slow—often taking months of tedious hand-editing per organ. Offline ML solves real pain points that directly advance Schwellwerk's **10× usability** goal:

1. **Automated Attack / Sustain / Release Boundary & Chiff Detection:** Lightweight spectral-flux + neural onset/offset classifiers can precisely identify pallet-noise pre-roll, chiff onset, steady-state lock-in, and key-release initiation across thousands of raw recordings—preventing the common sample-set bug of clipping quiet initial jet noise before tone onset.
2. **Phase-Aligned Optimal Loop-Point Finding:** Finding click-free, modulation-free multi-loop segments across thousands of pipes (especially tremulants, celestes, and slightly unsteady historic wind) is one of the worst bottlenecks in organ sampling. Combining classical phase/pitch-synchronous correlation with learned perceptual seam-harshness metrics (analogous to neural seam/perplexity evaluation in recent audio looping research) can automatically propose and score multiple optimal loop regions per pipe.
3. **Voicing Profiling & Stop-Level Equalization/Leveling:** A neural/DSP acoustic analyzer can measure every pipe in a rank for fundamental pitch (in cents relative to historic temperaments), harmonic centroid, odd/even partial ratio, chiff energy, and loudness (LUFS/Bark loudness), automatically flagging outliers (a badly tuned pipe, a mic bump, a noisy release) and enabling "smart voicing" macros (e.g., smoothly matching historic temperament or regulating uneven ranks without flattening authentic pipe-to-pipe character).
4. **Recording Denoising & Artifact Inpainting:** Off-the-shelf or organ-finetuned neural restoration models (diffusion or Mel-Band RoFormer variants) can cleanly strip low-frequency church HVAC rumble, distant traffic, clock chimes, and blower motor hum from raw sample recordings offline—tasks where a sample-set producer can A/B audition every cleaned pipe before shipping.
5. **Intelligent Registration & Acoustic Matching:** Because Schwellwerk can analyze the spectral fingerprint of any loaded organ (even third-party ODF/sample sets), lightweight ML classifiers can auto-tag stop families (Principal, Flute, String, Reed, Mutation, Mixture), pitch footages, and tonal brightness—enabling intelligent automatic registration assistants, cross-organ registration translation (mapping a Bach registration from a Silbermann organ onto a Cavaillé-Coll), and smart polyphony voice-stealing prioritization (preserving audibly salient upper partials and exposed solo voices over masked inner-voice release tails).

---

### 10. Critical Synthesis: What Is Practical in 2026?

To avoid bolting hype onto a precision instrument, Schwellwerk should enforce a three-tier policy:

- **Tier 1 — Build now (production-ready, high ROI):** Offline-trained **DiffFDN / DiffGFDN** coupled-volume reverb compiled to pure classical DSP [12, 13]; **offline ML sample-set studio** (HVAC/blower denoising, attack/chiff/release segmentation, perceptual loop optimization, rank-wide voicing/tuning diagnostics, and rank-constrained late-tail separation [14, 20, 23]); and **offline ML parameter fitting** for secondary waveguide/modal/DWTS extensions [3, 7].
- **Tier 2 — Experimental bus-level only (never per-voice):** At most 1–8 tiny **RTNeural** bus models (< 2% core each) [28] if blind listening tests beat analytical DSP; offline-only missing-pipe synthesis via DWTS/SiFi-GAN/BigVGAN [3, 25, 26] audited before baking to PCM.
- **Tier 3 — Explicitly reject in 2026:** Per-voice RAVE/BRAVE/vocoders [5, 6, 24–27] (30×–500× over CPU budget, broken phase/transients); neural audio codecs for sample storage/playback [15–18] (broken multi-mic phase, non-loopable frames, summed GAN noise, slow CPU decode); discrete GPU inference inside the audio callback; and naive single-clip blind dereverberation marketed as "instant anechoic conversion."

---

## Implications for Schwellwerk

1. **Enforce "Differentiable Offline, Pure DSP Realtime."** Keep the live audio engine 100% deterministic, lock-free, allocation-free native SIMD DSP (Rust or C++). Never call Python, PyTorch, ONNX Runtime, or discrete GPUs from the audio thread; export offline ML results exclusively as classical DSP parameters (FDN matrices, biquad coefficients, wavetables, or voicing curves).
2. **Make Division-Aware Hybrid ER + DiffGFDN Reverb a Flagship Feature.** Replace Hauptwerk/GrandOrgue's binary wet-vs-static-convolution compromise with per-division early reflections (Hauptwerk, Positiv, Pedal, enclosed Swell) feeding a shared multi-slope **DiffGFDN** [12, 13] fitted offline to measured cathedral RIRs—unlocking real-time listener distance, swell-shutter acoustic coupling, and room decay scaling from dry/semi-dry sets at < 1.5% CPU.
3. **Ship an Offline "Schwellwerk Studio / Importer" ML Pipeline for 10× Usability.** Use PyTorch/ONNX (with optional GPU acceleration) strictly offline to analyze third-party and native sample sets: auto-tag stop families and pitch/voicing outliers, clean HVAC/blower noise, optimize phase-aligned loop points and release transitions, and extract division-level RIRs from all 61 release tails for optional semi-dry tail attenuation.
4. **Use Lossless Compression + NVMe Streaming, Not Neural Codecs.** Pair fast-decoding lossless formats (WavPack, FLAC, or a SIMD-friendly sample-seekable lossless frame codec) with direct-from-NVMe streaming (caching only attack heads and release headers in RAM) to solve the 64 GB RAM barrier while preserving bit-exact phase coherence.
5. **Reserve Offline-Fitted Physical/DWTS Models for Post-MVP Extensions.** Apply Gabrielli-style parameter fitting [7] and DWTS [3] to extend short-compass historic organs, create < 50 MB travel/practice modes, and fit continuous wind-pressure droop response curves from multi-pressure pipe captures.
6. **Gate Every ML Feature Behind Blind Organist ABX Tests.** Validate any restoration, dereverberation, missing-pipe, or DiffGFDN model on four brutal organ stress cases: (a) solo 8' Principal chiff and steady tone, (b) 32' + 16' pedal reeds, (c) full Plenum with high Mixtures/Cymbales (exposing summed noise floor and aliasing), and (d) exposed Voix Céleste slow beating (exposing phase/pitch instability).

---

## Open questions

- **Rank-level blind dereverberation quality ceiling:** How many dB of reverberation reduction can be achieved on real wet cathedral sample sets (e.g., 4–6 s $T_{60}$) when a diffusion or Mel-Band RoFormer model is conditioned on a *jointly estimated division RIR* extracted from all 61 release tails—before trained organists detect timbre/chiff degradation in blind ABX tests?
- **Swell-box coupled-volume modeling in DiffGFDN:** Can a two-volume DiffGFDN (small damped swell chamber coupled via a time-varying shutter-aperture matrix to a large cathedral nave) faithfully reproduce the real-world phenomenon where closing the swell shutters changes both spectral coloration *and* the early-to-late reverberation ratio, using real dual-measurement RIRs (box open vs. box closed)?
- **Pipe-organ-specific training corpora for offline restoration:** Most public dereverberation and vocoder datasets (LibriTTS, ReverbFX singing voice, MUSDB18) barely contain solo pipe organ recordings. Would building an internal synthetic paired dataset (anechoic/close-mic open-license organ pipes convolved with diverse cathedral RIRs + real church HVAC/blower noise) suffice to train a lightweight, domain-specialized Mel-Band RoFormer / BUDDy restoration model?
- **Differentiable aeroacoustic fitting for reeds vs. flues:** Gabrielli et al. [7] demonstrated ML parameter estimation on *flue* pipes; how well does a similar multi-stage neural + SAV-modal [10] or waveguide optimization work for *beating reed* pipes (Trompette, Oboe, Regal), whose shallot-tongue impact nonlinearity is much sharper and richer in upper harmonics?
- **Exact multi-core SIMD ceiling for DiffGFDN + early reflections:** What is the measured CPU footprint and cache behavior on consumer x86 (AVX2/AVX-512) and Apple Silicon (NEON) when running 6–8 independent division-specific early-reflection convolvers feeding a multi-band 16-to-32-line DiffGFDN alongside 1,000+ active PCM voices at a 64-sample (1.33 ms) buffer?

---

## Sources

[1] J. Engel, L. Hantrakul, C. Gu, and A. Roberts, "DDSP: Differentiable Digital Signal Processing," *ICLR 2020* / arXiv:2001.04643. https://arxiv.org/abs/2001.04643

[2] B. Hayes, J. Shier, G. Fazekas, A. McPherson, and C. Saitis, "A Review of Differentiable Digital Signal Processing for Music & Speech Synthesis," *Frontiers in Signal Processing* / arXiv:2308.15422 (2023). https://arxiv.org/abs/2308.15422

[3] S. Shan, L. Hantrakul, J. Chen, M. Avent, and D. Trevelyan, "Differentiable Wavetable Synthesis," *ICASSP 2022* / arXiv:2111.10003 (2021). https://arxiv.org/abs/2111.10003

[4] L. Renault, R. Mignot, and A. Roebel, "DDSP-Piano: A Neural Sound Synthesizer Informed by Instrument Knowledge," *Journal of the Audio Engineering Society (JAES)*, Vol. 71, No. 9, pp. 552–565 (2023) (and DAFx20in22). Official implementation: https://github.com/lrenault/ddsp-piano

[5] A. Caillon and P. Esling, "RAVE: A variational autoencoder for fast and high-quality neural audio synthesis," arXiv:2111.05011 (2021). https://arxiv.org/abs/2111.05011 (Official repository: https://github.com/acids-ircam/RAVE)

[6] F. Caspe, J. Shier, M. Sandler, C. Saitis, and A. McPherson, "Designing Neural Synthesizers for Low-Latency Interaction" (BRAVE), arXiv:2503.11562 (2025). https://arxiv.org/abs/2503.11562

[7] L. Gabrielli, S. Tomassetti, S. Squartini, C. Zinato, and S. Guaiana, "A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation," arXiv:1809.05483 (2018). https://arxiv.org/abs/1809.05483

[8] P. Tablas de Paula, J. O. Smith, V. Välimäki, and J. D. Reiss, "Four Decades of Digital Waveguides," arXiv:2604.12878 (2026). https://arxiv.org/abs/2604.12878

[9] J. W. Lee, J. Park, M. J. Choi, and K. Lee, "Differentiable Modal Synthesis for Physical Modeling of Planar String Sound and Motion Simulation," arXiv:2407.05516 (2024). https://arxiv.org/abs/2407.05516

[10] V. Zheleznov, S. Bilbao, A. Wright, and S. King, "Stable Differentiable Modal Synthesis for Learning Nonlinear Dynamics," arXiv:2601.10453 (2026). https://arxiv.org/abs/2601.10453

[11] S. Lee, H.-S. Choi, and K. Lee, "Differentiable Artificial Reverberation," *IEEE/ACM Transactions on Audio, Speech, and Language Processing* / arXiv:2105.13940 (2021). https://arxiv.org/abs/2105.13940

[12] G. Dal Santo, K. Prawda, S. J. Schlecht, and V. Välimäki, "Optimizing tiny colorless feedback delay networks," arXiv:2402.11216 (2024) (expanding DAFx-23). https://arxiv.org/abs/2402.11216 (Companion code: https://github.com/gdalsanto/diff-fdn-colorless)

[13] O. Das, G. Dal Santo, S. J. Schlecht, V. Välimäki, and Z. Cvetković, "Differentiable Grouped Feedback Delay Networks for Learning Coupled Volume Acoustics," arXiv:2508.06686 (2025). https://arxiv.org/abs/2508.06686

[14] C. J. Steinmetz, V. K. Ithapu, and P. Calamia, "Filtered Noise Shaping for Time Domain Room Impulse Response Estimation From Reverberant Speech" (FiNS), *WASPAA 2021* / arXiv:2107.07503 (2021). https://arxiv.org/abs/2107.07503

[15] A. Défossez, J. Copet, G. Synnaeve, and Y. Adi, "High Fidelity Neural Audio Compression" (EnCodec), arXiv:2210.13438 (2022). https://arxiv.org/abs/2210.13438

[16] R. Kumar, P. Seetharaman, A. Luebs, I. Kumar, and K. Kumar, "High-Fidelity Audio Compression with Improved RVQGAN" (Descript Audio Codec / DAC), *NeurIPS 2023* / arXiv:2306.06546 (2023). https://arxiv.org/abs/2306.06546 (Official repository: https://github.com/descriptinc/descript-audio-codec)

[17] Y.-C. Wu, I. D. Gebru, D. Marković, and A. Richard, "AudioDec: An Open-source Streaming High-fidelity Neural Audio Codec," *ICASSP 2023* / arXiv:2305.16608 (2023). https://arxiv.org/abs/2305.16608

[18] H. Wu, B. V. Do, N. Suda, J. Chan, and Madhavan C R, "T-Mimi: A Transformer-based Mimi Decoder for Real-Time On-Phone TTS," arXiv:2601.20094 (2026). https://arxiv.org/abs/2601.20094

[19] J. Richter, S. Welker, J.-M. Lemercier, B. Lay, and T. Gerkmann, "Speech Enhancement and Dereverberation with Diffusion-based Generative Models" (SGMSE+), *IEEE/ACM TASLP* / arXiv:2208.05830 (2022). https://arxiv.org/abs/2208.05830

[20] E. Moliner, J.-M. Lemercier, S. Welker, T. Gerkmann, and V. Välimäki, "BUDDy: Single-Channel Blind Unsupervised Dereverberation with Diffusion Models," *IWAENC 2024* / arXiv:2405.04272 (2024), https://arxiv.org/abs/2405.04272 ; and extended journal version "Unsupervised Blind Joint Dereverberation and Room Acoustics Estimation with Diffusion Models," arXiv:2408.07472 (2024), https://arxiv.org/abs/2408.07472

[21] J. Richter, T. Svajda, and T. Gerkmann, "ReverbFX: A Dataset of Room Impulse Responses Derived from Reverb Effect Plugins for Singing Voice Dereverberation," arXiv:2505.20533 (2025). https://arxiv.org/abs/2505.20533

[22] S. Rouard, F. Massa, and A. Défossez, "Hybrid Transformers for Music Source Separation" (HT Demucs), *ICASSP 2023* / arXiv:2211.08553 (2022). https://arxiv.org/abs/2211.08553

[23] J.-C. Wang, W.-T. Lu, and M. Won, "Mel-Band RoFormer for Music Source Separation," *ICASSP 2024* / arXiv:2310.01809 (2023). https://arxiv.org/abs/2310.01809

[24] J. Kong, J. Kim, and J. Bae, "HiFi-GAN: Generative Adversarial Networks for Efficient and High Fidelity Speech Synthesis," *NeurIPS 2020* / arXiv:2010.05646 (2020). https://arxiv.org/abs/2010.05646

[25] S. Lee, W. Ping, B. Ginsburg, B. Catanzaro, and S. Yoon, "BigVGAN: A Universal Neural Vocoder with Large-Scale Training," *ICLR 2023* / arXiv:2206.04658 (2022). https://arxiv.org/abs/2206.04658

[26] R. Yoneyama, Y.-C. Wu, and T. Toda, "Source-Filter HiFi-GAN: Fast and Pitch Controllable High-Fidelity Neural Vocoder" (SiFi-GAN), *ICASSP 2023* / arXiv:2210.15533 (2022). https://arxiv.org/abs/2210.15533

[27] H. Siuzdak, "Vocos: Closing the gap between time-domain and Fourier-based neural vocoders for high-quality audio synthesis," *ICLR 2024* / arXiv:2306.00814 (2023). https://arxiv.org/abs/2306.00814 (Official repository: https://github.com/gemelo-ai/vocos)

[28] J. Chowdhury, "RTNeural: Fast Neural Inferencing for Real-Time Systems," arXiv:2106.03037 (2021). https://arxiv.org/abs/2106.03037 (Official repository: https://github.com/jatinchowdhury18/RTNeural)

[29] V. Ackva and F. Schulz, "ANIRA: An Architecture for Neural Network Inference in Real-Time Audio Applications," arXiv:2506.12665 (2025). https://arxiv.org/abs/2506.12665

[30] Modartt, "Organteq 2: Physically Modelled Pipe Organ," product documentation. https://www.modartt.com/organteq
