# Synthesis lineage: from electronic-organ patents to measured and modeled pipes

Research note, 2026-12-16. Scope: overlooked historical and modern synthesis methods relevant to Schwellwerk; audit of claims in research notes 13–15 and 20; reproducible benchmark against sample playback. This is a bounded first pass, not an exhaustive bibliographic census. Primary full texts found are linked below; unavailable proceedings, patent figures not inspected at full resolution, and unverified claims are explicitly marked as gaps.

## Executive findings

The strongest historical lesson is not that electronic organs converged on one “correct” pipe model. They developed several independently useful strategies:

1. **Additive frequency-domain design** (Hammond/Peterson era): control partial amplitudes and their phase/cancellation; solve smooth register transitions and predictable chord summation.
2. **Waveform/filter-bank synthesis** (Conn and related instruments): generate a small set of source waveforms, combine/filter them into stop colors.
3. **Transient/steady-state separation** (late-1980s/1990s patents): recognize that a steady spectrum alone does not reproduce speech; give attack and sustain distinct generators/envelopes.
4. **Compact spectral representations** (line-spectrum pairs, then per-partial IIR envelopes): encode many voices compactly and permit subtle phase modulation.
5. **Measured additive reconstruction** (Márkus/Bank, Aeolus): use measured pipe spectra and attacks, and move expensive summation out of the runtime path by precomputing a loop/wavetable.
6. **Physical waveguides and analysis-by-synthesis** (Zinato/Viscount; Gabrielli et al.; modern waveguide work): retain an excitation/resonator interpretation, but tune model parameters against recordings rather than trust geometry alone.

No method dominates all axes. Samples preserve a specific pipe’s microscopic irregularity, room and transient waveform; their weakness is fixed behavior and storage/streaming. Additive and wavetable methods are compact and controllable, but are not automatically low-CPU if many partials are generated live. Physical models provide coherent response to pressure and excitation but introduce parameter-fitting and compute problems. The likely high-value design is therefore a **renderer portfolio plus offline compiler**, not “replace samples with synthesis.”

The most important correction to notes 13–15: prior notes sometimes turn plausible engineering estimates or vendor/forum assertions into hard conclusions. There is evidence for a measured additive organ model and for a small fixed-point DSP implementation, but not enough evidence to assert broad consumer-CPU polyphony, universal neural-codec failure, or 10× benefits. In particular, phase is not a single yes/no property: sample looping needs waveform continuity, additive synthesis needs deliberate phase trajectories, and physical oscillators may require phase determinism for reproducibility but not necessarily phase locking between independent real pipes.

## 1. Historical lineage: what the patents actually solved

### 1.1 Hammond’s 1940 additive-system problem statement

Laurens Hammond, US Patent **2,227,068**, “Electrical musical instrument,” granted 31 December 1940, is a valuable primary text rather than merely a historical curiosity: https://patents.google.com/patent/US2227068A/en . The patent explicitly defines an additive system in which the amplitude of each chord component equals the sum of like-frequency partials contributed by the notes. Its practical requirements include chord timbre not changing conspicuously, approximate loudness growth with note count, and no abrupt timbral changes between adjacent notes. It also describes attack/decay control by switched capacitance and discusses reducing high-frequency harmonic content gradually.

This is a **design idealization**, not an acoustic law. Real organ pipes at nominally identical frequency need not have phase-aligned partials; Hammond’s later patent text explicitly notes that like-frequency partials from distinct pipes may add according to their phase angles. Therefore “additive summation” does not mean sum magnitudes or force phase coherence. It means linear waveform superposition, where phase determines interference. A convincing VPO must not normalize every chord component as if stop addition were perceptually independent, nor assume all partials add constructively.

Patent pages include the complete description, claims, and scanned figures; useful reproductions and line-readable text are linked at the patent page. Specific figure/page citations have not yet been checked against the USPTO image sequence (gap).

### 1.2 Harmonic buses, high-partial generation and phase management

Hammond, US Patent **2,216,513**, filed 1938 and granted 1940, describes harmonically related generators, DC-controlled harmonic buses, key switches, and collective attack/decay shaping: https://patents.google.com/patent/US2216513A/en . It is notable for discussing partials across pitches and for acknowledging phase-dependent non-algebraic addition. The architecture’s enduring principle is **share harmonic resources where possible**, but its hardware implementation is not directly equivalent to modern per-pipe sampled voices: shared oscillators make multiple notes phase-related in ways real pipes are not.

US Patent **3,757,023**, “Harmonic synthesis organ system” (Peterson), describes complex tone generators, partial-specific headers, octave-grouped attenuation, and sharp-cutoff filtering to isolate harmonics: https://patents.google.com/patent/US3757023A/en . This is a useful historical analogue for a compiler that generates spectral components once and routes them through stop/footage controls. The octave grouping is also a warning: a convenient circuit control does not guarantee smooth timbral interpolation through the compass.

US Patent **1,178,100** (CBS/Leslie, British publication; 1968 filing, 1970 publication) combines sine generators for low partials with composite generators for higher partials and explicitly says lower harmonics can be kept exactly in tune to reduce beating in certain combinations: https://www.search-for-intellectual-property.service.gov.uk/GB1178100 . This is a deliberate, useful *electronic-organ* compromise, but it can conflict with natural pipe ensemble behavior. A Schwellwerk “stable electronic organ” mode could use it; a measured pipe mode should not silently impose perfect phase/tuning relations.

### 1.3 A striking overlooked patent: cancellation control by 90-degree phase shift

Peterson, US Patent **4,104,946**, “Voicing system for electronic organ,” granted 8 August 1978: https://patents.google.com/patent/US4104946A/en . It describes deriving contrasting waveforms by integration/differentiation and notes that the conversions shift harmonics by approximately 90 degrees, enabling selective combination of stops while minimizing unwanted harmonic cancellation.

This matters because it directly contradicts a simplistic “phase is discarded by the ear” interpretation of spectral synthesis. Phase may be weakly perceptible for one steady isolated tone under some conditions, yet it controls cancellation/beating when several sources are mixed. Historical organ designers treated relative phase as a practical voicing parameter. Modern tests should separately evaluate (a) isolated-pipe timbre, (b) stops sharing exact partial frequencies, and (c) slightly detuned celestes/mixtures.

### 1.4 Stop colors from a few source waveforms

Conn, US Patent **2,498,337**, “Electrical musical instrument,” describes note oscillators with two outputs of different harmonic content, stop mixers combining these sources, and optional tremolo: https://patents.google.com/patent/US2498337A/en . The patent’s economy is the source-filter idea: synthesize a few base timbres then combine/filter them. This is attractive for a low-memory engine but risks making every pipe in a stop share one underlying spectral family. Modern hybrid design can preserve the economy while adding per-pipe deviations and measured transient variants.

US Patent **3,748,944**, “Integrated circuit synthesis and bright wave organ system,” combines top-octave note signals and derives other pitches by frequency division: https://patents.google.com/patent/US3748944A/en . Such divider architectures create stable phase relationships and low hardware cost. Their musical virtues (tuning, repeatability, compactness) are not the same as reproducing independent acoustic pipes.

### 1.5 Attack versus steady state becomes explicit

European patent **EP0149896B1**, “Method and apparatus for dynamic reproduction of transient and steady state voices in an electronic musical instrument,” published 4 April 1990: https://data.epo.org/publication-server/rest/v1.2/publication-dates/19900404/patents/EP0149896NWB1/document.html . Its text explicitly names organ-pipe attacks as potentially pronounced “tuned wind or noise” and treats harmonic change over time as a major realism cue. This is a conceptual ancestor of modern transient-plus-sustain renderers: the attack should not be reduced to a scalar fade-in of a static spectrum.

**Audit:** Notes 14 and 20 correctly emphasize transient/sustain distinctions, but the lineage is older and broader than SMS or Aeolus. The patent establishes the recognized engineering problem; it does not establish that its proposed implementation is perceptually successful for organ pipes.

## 2. Organ-specific signal models: primary evidence and limits

### 2.1 Márkus (2000): measured harmonics, IIR transients and resonant noise

János Márkus, “Signal Model Based Synthesis of the Sound of Organ Pipes,” full paper: https://dsp.mit.bme.hu/userfiles/publikaciok/markus_tv00.pdf . The paper’s abstract describes time-domain additive synthesis with independent IIR filters per harmonic for transient behavior, plus a filtered noise generator. The full text gives the concrete pipeline:

- Record pipe notes at 44.1 kHz/16-bit.
- Separate stationary, attack and decay portions.
- Estimate stationary partial magnitudes from a 65,536-point DFT with Blackman window.
- Isolate harmonics, take Hilbert envelopes, fit low-order (third-order in the demonstrated method) IIR step responses using Prony initialization and Steiglitz–McBride refinement.
- Subtract discrete components, fit 10–14 second-order resonators to peaks in the averaged noise spectrum, then use these as a filtered-noise model.
- A 16-bit fixed-point DSP implementation reportedly renders **three simultaneous sounds, each with eight harmonics, at 22.05 kHz**.

The paper reports good stationary-spectrum agreement; attack-envelope fit is better for lower harmonics with higher SNR and worsens for upper harmonics. Its own stated result is therefore bounded: it supports compact per-partial envelope fitting, not a demonstration of modern full-organ polyphony or phase-perfect reconstruction. The three-sound benchmark is valuable historical measured evidence, but DSP, sampling rate, code, and timing methodology are not specified enough for a modern apples-to-apples CPU claim.

### 2.2 Bank et al. (2004): the “signal model can stand in for physics” argument

Balázs Bank, János Márkus, Attila Nagy, László Sujbert, “Signal- and Physics-Based Sound Synthesis of Musical Instruments,” *Periodica Polytechnica* 47(3–4), 269–295 (2004), full text: https://pp.bme.hu/ee/article/download/957/565/4863 . It expands the Márkus organ model and compares signal- and physics-based methods across organ, piano and violin.

Key organ-specific details:

- The proposed signal model is a periodic Fourier-series generator, independent per-harmonic attack/decay envelope filters, and filtered wind-noise.
- Noise is modeled by about **6–10 second-order resonators** in the later description (the earlier Márkus paper gives 10–14); this is a real version/method difference, not necessarily a contradiction.
- The authors argue that third-order envelope filters can approximate organ-pipe behavior and are “equivalent” in a limited linearized sense to several coupled waveguides.
- They explicitly state that the organ’s continuously excited nonlinear source is being replaced by a higher-order linear signal model; the equivalence is conditional, not proof that the nonlinear jet is physically irrelevant.
- They argue the pipe sound is player-invariant and inter-pipe coupling negligible, hence independent signal models are appropriate.

That last claim conflicts with the experimental synchronization literature cited in notes 13 and with wind-system coupling discussions in note 14. Resolution: **coupling is context-dependent and scale-dependent**. A single-pipe renderer can be independent for many everyday cases; closely spaced pipes, shared wind supply, and acoustic feedback can synchronize or pull pitch. The Bank statement is not an all-organ theorem.

### 2.3 Line spectrum pairs (LSP): compactness and controlled micro-variation

“The use of line spectrum pairs for the production of pipe organ-like sounds,” ICASSP 1988: https://doi.org/10.1109/ICASSP.1988.197167 . The searchable abstract reports compact LSP representations capable of specifying thousands of individual sounds, with easy voicing modifications and playback-time LSP changes for subtle phase modulation. It explicitly proposes pipe-to-pipe and cycle-to-cycle variation as a naturalness cue.

LSPs are stable spectral-envelope parameters traditionally associated with LPC; they represent a filter/envelope compactly, not an automatically phase-accurate waveform. This distinction is important: an LSP-derived source-filter model can represent formant-like pipe coloration efficiently, but it does not by itself supply a correct attack, a cycle waveform, a room, or phase-consistent multi-microphone outputs. Full proceedings PDF and figure-level inspection not recovered in this pass (gap).

### 2.4 Nonlinear modal / independent-component proposal (2011): promising but weakly established

“Modeling and Generating Organ Pipes Self-Sustained Tones by Using ICA,” *Journal of Signal and Information Processing* (2011): https://doi.org/10.4236/jsip.2011.23018 . Full article claims that ICA decomposes selected pipe recordings into three nonlinear self-sustained oscillator modes, fitted by an Andronov-like oscillator, and reports high waveform correlation (0.9893 for one cited component; lower for another) plus a preference test against linear oscillator models and recordings.

This source is a useful overlooked counterexample to the assumption that all practical alternatives are Fourier partials or conventional jet waveguides. However, its evidence is narrow: a small note set, highly specific oscillator parameter fitting, and no independent replication found. The article’s use of “full tone” and waveform correlation should not be read as broad proof of general pipe-family synthesis. It merits reproduction only after verifying audio stimuli, test design, and model stability across pitch and dynamics.

### 2.5 Efficient digital waveguide synthesis (2021) and newer physical modeling

“Efficient digital waveguide synthesis of a pipe organ,” *JASA Express Letters* (2021), DOI: https://doi.org/10.1121/10.0008027 . Search-accessible abstract states a scalable lossy digital waveguide framework whose parameters change based on pipe geometry, and notes modeling and computational demands grow for even a small organ. Full text should be obtained through the publisher or author repository before relying on quantitative costs; no CPU-per-pipe or listening-test numbers were confirmed in this pass.

This is not interchangeable with the open-loop/independent-excitation structure in US7442869B2 or a fitted modal model. “Digital waveguide” names a family of delay-line resonator models; the excitation, loss filters, termination and parameter scheduling determine the actual synthesis.

## 3. Analysis-by-synthesis, phase and periodicity

### 3.1 Analysis-by-synthesis is more than spectral matching

The historical and modern organ models imply a useful fitting loop:

1. Analyze a real recording into candidate parameters.
2. Synthesize with those parameters.
3. Compare resynthesis to the *time-aligned* original using perceptual and signal metrics.
4. Refine parameters, while constraining stability and plausible pitch/timbre trajectories.

Márkus fits transient envelopes in the time domain after narrowband filtering; Gabrielli et al. (2018) use learned initialization followed by heuristic/stochastic optimization of a physical model (source listed in note 13: https://arxiv.org/abs/1809.05483). These are complementary: a low-order signal model is easier to fit and can preserve the observed sound; a physical model yields interpretable controls but has unstable/non-smooth regions. Neither demonstrates that a generic STFT magnitude loss is sufficient.

Suggested losses for a pipe:

- Multi-resolution log-magnitude spectrum (attack and sustain separately).
- Partial frequency and amplitude trajectory error, including non-integer transient peaks.
- Phase-aligned waveform error only where exact alignment and same take make it meaningful.
- Inter-channel phase/coherence for stereo recordings.
- Residual-band power and modulation statistics, not only static noise spectrum.
- Penalize discontinuous attack-to-sustain handoffs, overblowing or unstable model parameter regions.
- Listening tests on isolated pipe, repeated notes, stop combinations, and exposed celestes.

Analysis-by-synthesis is vulnerable to overfitting one recording phase and mic position. Use separate takes/notes for validation; preserve a PCM bypass as ground truth.

### 3.2 Phase continuity: different requirements were conflated

“Phase continuity” can mean at least four things:

1. **Within a synthesized partial:** integrate instantaneous frequency into phase, \(\phi_k[n+1]=\phi_k[n]+2\pi f_k[n]/f_s\), rather than resetting phase at control frames. This avoids clicks and spurious sidebands during pitch modulation.
2. **Attack-to-sustain handoff:** match phase, amplitude, and local waveform at a splice, or crossfade a recorded attack into a sustain representation. Matching magnitude only may create a transient dip or combing.
3. **Loop periodicity:** a loop must join smoothly in waveform and preferably slope/spectral content; phase-aligned loop finding matters for tonal samples. Multiple loops and modulation-aware loops may be needed.
4. **Inter-pipe coherence:** independent pipes need not begin at common phase; natural acoustic superposition often produces beating. But multiple sample perspectives of the *same* pipe and deterministic comparison renders must maintain stable relative phase.

Thus notes 14 and 15 are directionally right to value phase, but claims that a neural codec necessarily destroys organ realism through phase alone are too categorical without controlled measurements. A codec may harm attacks, random access, noise, or stereo coherence; tests must isolate each mechanism. Similarly, phase-insensitive listening studies on single notes do not prove that phase can be ignored in rank mixtures.

### 3.3 Periodicity suppression / anti-loop repetition: the evidence gap

Periodic sustains can reveal loops through repeated noise, identical micro-modulation, or long-term phase patterns. Aeolus injects smoothed pitch instability; the LSP paper proposes cycle/pipe variation; SMS allows stochastic residual; these methods reduce *perceptual repetition* but do not necessarily suppress acoustic periodicity in the strict signal-processing sense. Too much random modulation becomes chorus or instability and can degrade tuning/ensemble clarity.

The useful distinction:

- **Loop seam suppression:** optimize boundary and crossfade.
- **Cycle repetition suppression:** add bounded, spectrally controlled variation in residual/noise or measured modulation.
- **Rank-level decorrelation:** avoid identical noise streams and identical phases across cloned voices.
- **Acoustic beating:** preserve small measured pitch differences rather than randomize every pipe independently.

No dedicated organ study with a controlled periodicity-detection threshold or comparison of loop lengths/variation algorithms was found in this pass. Notes 14/20 should not imply that pitch jitter alone is validated as the preferred cure.

## 4. Audit of prior synthesis claims (13, 14, 15, 20)

### Supported / strengthened

- **Specific pipe recordings remain a formidable reference**: source data captures idiosyncratic spectrum, attack, room and noise; additive models are useful for control and missing-note interpolation, not automatically better fidelity. Supported by the tradeoffs in Bank et al. and the measured Márkus model.
- **Transient modeling deserves first-class treatment**: patents, Márkus and SMS lineage all independently establish attack evolution as essential. The “static spectrum plus fade” shortcut is weak.
- **Precompute plus wavetable is a consequential CPU technique**: Aeolus avoids summing dozens of partials per sample by building waveform caches; this is a stronger empirical design example than estimating oscillator FLOPs alone.
- **Noise is pipe-specific and may be structured**: Márkus fits multiple resonant peaks, not merely a generic white-noise bed.
- **Physical models need fitting**: geometry and idealized equations do not directly specify a convincing individual pipe. Gabrielli’s multi-stage estimation is direct evidence for analysis-assisted voicing.
- **Model classes are not mutually exclusive**: the plugin lineage (Aeolus + chiff + convolution; samples + modeled modulation) supports modular allocation.

### Needs qualification or correction

- **“200–2,000 voices routinely” / neural CPU conclusions (note 15):** These are scenario assumptions, not a universal organ workload. Voice count depends on stop count, couplers, release policy, stereo perspectives and voice stealing. Compute must be measured using specified hardware, buffer, sample format, polyphony distribution and renderer. BRAVE’s reported single-voice RTF does not establish a universal infeasibility proof for all neural models; it does show that this particular architecture is ill-suited to naïve per-pipe scaling.
- **“Sample playback is 50–150 cycles/sample” (note 15):** plausible for a simple voice under selected interpolation/cache conditions but not substantiated as a universal measured value. Streaming, decompression, stereo, anti-alias filters, looping, envelopes and cache misses change cost.
- **“Additive has 150–500 partials for low pipes” (note 15):** Nyquist arithmetic gives a maximum harmonic count, not the number needed perceptually. The number of significant partials is pipe/stop/mic dependent; measure residual and listening thresholds. At 16.35 Hz, 500th partial is 8.2 kHz, but most pipes may not have meaningful energy there.
- **“High-quality best samples are exact” (notes 13/14):** samples are exact only for the recorded take, playback rate, loop/release construction and captured perspective. Looping can remove real nonstationarity; sampling does not grant continuous wind response or arbitrary pitch/temperament without transformation.
- **“Signal model is best because pipes are player-invariant and coupling negligible” (Bank et al.):** too broad. It describes conditions where an independent signal model is efficient. Inter-pipe synchronization, wind sag, tremulant and action variations remain real effects. Include a no-coupling mode and a coupled/pressure-driven mode rather than accepting either as universal.
- **“Aeolus 64 harmonics” (note 20):** the source model supports up to 64 harmonic levels, but the runtime voice is a generated wavetable, not 64 live oscillators. This distinction is important for CPU estimates.
- **“Differentiable models guarantee X” (note 15):** differentiability is a fitting tool, not a guarantee of identifiability, physical truth, or stable real-time quality. Keep this as an offline technique and compare with conventional optimization.
- **“Room and release tails jointly identify the room” (note 15):** a release tail is source-decay convolved with room decay, plus noise and possible nonlinear/position effects. A shared-room estimator is promising, but not uniquely identifiable from those tails without assumptions or reference measurements.
- **“Physis/Organteq internal structures” (note 13):** vendor claims and one patent are not proof that current commercial engines use the same public architecture. US7442869B2 is a specific patent, not a teardown of later product versions.
- **“No organ synthesis beyond early 2010s” (note 13):** this is false as a literature-search conclusion: there is at least the 2018 parameter-estimation paper, the 2021 efficient digital waveguide paper, the 2021 ICA article, and modern waveguide reviews. The field may be sparse, but “dormant” needs systematic bibliographic verification.
- **“Only three components”/“three nonlinear modes” (2011 ICA paper):** a claim in one paper, not an established general property of organ pipes.

### Contradictions to retain rather than smooth away

| Question | Claim A | Claim B | Interpretation |
|---|---|---|---|
| Pipe independence | Bank et al. say inter-pipe coupling is negligible for their signal-model use case. | Experimental synchronization work and physical modeling treat coupling as real. | Low-order everyday renderer may omit it; test shared-wind and near-field cases separately. |
| Phase | Some spectral models treat phase as less useful than spectral envelope. | Patents explicitly engineer phase offsets to avoid stop-combination cancellation; multi-mic samples need coherence. | Phase importance depends on task and mixture; do not generalize from isolated-tone perception. |
| Physical vs signal model | Physical models expose causal controls. | Signal models can reproduce one observed pipe more directly and compactly. | Different objectives; compare at equal quality/compute and capture conditions. |
| Noise | “Noise” can be stochastic residual. | Pipe noise can contain resonant peaks and recognizable transient structure. | Use band/resonator model or recorded transient where needed, not undifferentiated white noise. |
| Exact samples vs natural behavior | A sample is a high-fidelity recording. | Repeated loops and fixed takes can sound static; modeled variation can feel alive. | Preserve reference PCM and add carefully measured variability, not arbitrary jitter. |

## 5. Reproducible comparison against sample playback

### 5.1 Question and preregistration

Compare renderers for the *same source organ/rank*:
A. original PCM samples (reference baseline),
B. PCM with conventional loop and release,
C. additive partials + filtered residual + recorded attack/release,
D. precomputed periodic wavetable + recorded transient,
E. fitted physical waveguide/modal model,
F. hybrid runtime model selected by confidence.

Primary question: at equal loudness and controlled source/room conditions, what quality/memory/CPU tradeoff does each renderer achieve? Do not claim a model “beats samples” if it is trained/fitted from the same test recording without held-out material.

Preregister primary endpoint (organist preference or non-inferiority) and secondary endpoints (timbral identity, chiff, pitch stability, loop audibility, stereo image, perceived liveliness). Freeze parameters before blind tests.

### 5.2 Dataset and capture

- At minimum: one flue rank each of open principal, stopped flute, string; one reed rank; one mixture rank. Include low, middle and high compass notes; preferably full rank.
- Record 3 independent takes per pipe: fit on takes 1–2; held-out evaluation on take 3. Record 48 kHz/24-bit or better, fixed mic and gain, no clipping, room/position metadata.
- Capture close perspective plus room perspective; log wind pressure if controllable. Capture onset, 8–15 s sustain, release tail and repeat attacks.
- Keep raw and processed data; publish hashes, alignment, source files where licensing permits, configuration files and scripts.
- A second “known dry” capture or anechoic/near-field reference is needed before claiming room separation.

### 5.3 Rendering conditions

- Same sample rate, channel layout, tuning, note-on/off times, gain, and output limiter policy. No hidden loudness normalization per method; use documented loudness match for listening.
- Test isolated pipes, repeated notes, octave/unison combinations, celeste-like detuning, 8' + 4' + mixture, and dense chord/tutti.
- Render both deterministic-seed and live-variation modes. Save seeds and voice allocation order.
- Test a sample playback baseline with (i) long one-shot sustain, (ii) best loop found by blinded/automated search, and (iii) a multi-loop variant. Avoid comparing an intentionally bad loop to a tuned model.
- For pitch modulation, include sample playback with high-quality resampling as well as unmodulated PCM. This distinguishes “model benefit” from poor baseline pitch shifting.

### 5.4 Quality measures

- Blind ABX plus MUSHRA-style ratings with organists and experienced sample-set builders; randomize, conceal renderer identity, and verify loudness match.
- Separate ratings for pipe identity, speech/chiff, sustain naturalness, release, ensemble blend, and spatial realism.
- Signal diagnostics: pitch cents trajectory; partial amplitude and frequency trajectories; log spectral distance; onset latency; attack-band energy; residual/noise-band spectrum and modulation; loop-seam discontinuity; stereo interchannel coherence; peak/RMS and crest factor.
- For exact reconstruction use aligned waveform error only on same-take, same-perspective renders. Do not use waveform correlation as the sole perceptual score.
- Report confidence intervals and listener count; retain negative results and examples.

### 5.5 CPU, memory, and latency

- Pin build/compiler/version, CPU model, OS, governor/power mode, thread count, buffer size (64/128/256), output channels and sample format.
- Measure callback worst-case and p99.9 duration over at least 10 minutes, xrun count, CPU cycles/instructions, cache misses, RAM resident set, disk reads, decode throughput, startup/load time, and voice-steal events.
- Polyphony schedule: 64, 128, 256, 512, 1,024, 2,048 voices, with realistic mix of attacks/sustains/releases and representative note pitches. Include dense low-register case (high partial/low-f0 burden) and high-register case (many partials above Nyquist).
- Separate per-voice cost from global reverb/spatialization. Report mono and stereo/multiperspective costs.
- Compare compressed PCM streaming and RAM-resident PCM, not only uncompressed RAM samples. Include wavetable cache bytes and model metadata.
- Warm caches and also test cold-start/storage; otherwise measurements confound DSP with I/O.
- Publish source and a command-line harness that can render identical MIDI/event streams to every backend.

### 5.6 Decision rule

Do not adopt a model because it is smaller. Adopt per pipe/family only if it meets a preregistered quality margin and yields a meaningful improvement in one or more of: memory footprint, load/streaming behavior, dynamic control, coverage, authoring effort, or expressive response. If the best result is sampled transient + wavetable sustain, that is a successful hybrid result, not a failure to achieve physical modeling.

## 6. Gaps and next retrieval priorities

1. **DAFx / ICMC / SMC full proceedings search:** this first pass found general SMS/phase-vocoder work and organ-specific papers outside those series, but did not systematically query every proceedings archive or inspect paper indexes. Search exact terms (“pipe organ”, “organ pipe”, “organ sound synthesis”, “church organ”, “organ rank”) across DAFx, ICMC, SMC, AES and NIME. Do not conclude absence from broad web search alone.
2. **International dissertations:** retrieve full dissertations from TU Eindhoven (Verge thesis is already linked in note 13), MIT (Skordos), Budapest University of Technology and Economics (Márkus/Bank lineage), and Japanese repositories (LES work). Search French HAL, German Hochschulschriften, Polish repositories and Nordic thesis archives. Record thesis language, figure/page references, and whether organ pipes or recorder proxies are studied.
3. **Patent family audit:** follow citations/families from US2227068, US2216513, US3757023, US4104946, EP0149896B1 and US7442869B2; inspect drawings at original resolution and find counterpart filings. Search patents after 1990 for sampled/transient/steady-state voice switching and randomized waveform/phase methods.
4. **Figures/pages:** this note gives primary full-text links but figure/page references are incomplete except the cited paper structures. Next pass should annotate exact pages/figures for Márkus Fig. 1–4, Bank et al. Fig. 1–3, patent block diagrams and claim numbers, and any reported listening-test tables.
5. **Quantified CPU/quality comparisons:** no retrieved organ paper gives modern CPU cost per voice against sample playback at equal quality. The Márkus three-voice 16-bit DSP result is historical; Organteq forum figures are anecdotal; current waveguide paper full-text results need inspection.
6. **Periodicity suppression:** no organ-specific controlled study was located comparing loop length, multiple loop regions, spectral modulation, random phase/noise, Aeolus-like pitch instability and sample playback. This is a tractable experiment.
7. **Listening evidence:** the 2011 ICA paper reports preference testing, but protocol/sample size needs primary-text audit and replication. No independent broad blind comparison of sample, additive, physical and hybrid engines was established here.
8. **Neural claims:** note 15 has extensive high-confidence numbers, but each must be traced to original benchmark conditions. For this lineage topic, neural codec rejection is not settled by the historic sources; test random access, transients and multichannel coherence separately.
9. **Commercial architecture:** public patent text is not a product teardown. Need product manuals, interviews, conference talks or independently reproducible tests before attributing exact algorithms to Viscount or Modartt.

## Sources and primary-text links

1. Laurens Hammond, US 2,227,068 A, *Electrical musical instrument*, 1940. Full text/figures: https://patents.google.com/patent/US2227068A/en
2. Laurens Hammond, US 2,216,513 A, *Electrical musical instrument*, 1940. https://patents.google.com/patent/US2216513A/en
3. R. Peterson, US 3,757,023 A, *Harmonic synthesis organ system*. https://patents.google.com/patent/US3757023A/en
4. CBS/Donald James Leslie, GB 1,178,100 A, *Electronic organ*, published 1970. https://www.search-for-intellectual-property.service.gov.uk/GB1178100
5. R. H. Peterson, US 4,104,946 A, *Voicing system for electronic organ*, 1978. https://patents.google.com/patent/US4104946A/en
6. C. G. Conn, US 2,498,337 A, *Electrical musical instrument*, 1950. https://patents.google.com/patent/US2498337A/en
7. *Integrated circuit synthesis and bright wave organ system*, US 3,748,944 A. https://patents.google.com/patent/US3748944A/en
8. *Method and apparatus for dynamic reproduction of transient and steady state voices in an electronic musical instrument*, EP 0149896 B1. Full text: https://data.epo.org/publication-server/rest/v1.2/publication-dates/19900404/patents/EP0149896NWB1/document.html
9. János Márkus, “Signal Model Based Synthesis of the Sound of Organ Pipes.” Full text: https://dsp.mit.bme.hu/userfiles/publikaciok/markus_tv00.pdf
10. Balázs Bank, János Márkus, Attila Nagy, László Sujbert, “Signal- and Physics-Based Sound Synthesis of Musical Instruments,” *Periodica Polytechnica* 47(3–4), 269–295 (2004). Full text: https://pp.bme.hu/ee/article/download/957/565/4863
11. “The use of line spectrum pairs for the production of pipe organ-like sounds,” ICASSP 1988. DOI: https://doi.org/10.1109/ICASSP.1988.197167
12. “Modeling and Generating Organ Pipes Self-Sustained Tones by Using ICA,” *Journal of Signal and Information Processing* (2011). https://doi.org/10.4236/jsip.2011.23018
13. “Efficient digital waveguide synthesis of a pipe organ,” *JASA Express Letters* (2021). https://doi.org/10.1121/10.0008027
14. C. Zinato et al., US 7,442,869 B2, organ flue-pipe physical-model synthesis. https://patents.google.com/patent/US7442869B2/en
15. L. Gabrielli, S. Tomassetti, S. Squartini, C. Zinato, S. Guaiana, “A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation” (2018). https://arxiv.org/abs/1809.05483
16. Xavier Serra and Julius O. Smith, “Spectral Modeling Synthesis: A Sound Analysis/Synthesis System Based on a Deterministic plus Stochastic Decomposition” (1990). Full text link in research note 14: https://repositori.upf.edu/server/api/core/bitstreams/3f0e259a-78c3-42ee-92b0-f5d91d9c05bf/content
17. Fons Adriaensen, Aeolus 0.10.4 source and overview; source-derived wavetable behavior described in research note 20: https://kokkinizita.linuxaudio.org/linuxaudio/downloads/aeolus-0.10.4.tar.bz2
18. Bank et al. also cite organ-pipe coupling/synchronization; see note 13 reference list, especially https://arxiv.org/pdf/physics/0506094
