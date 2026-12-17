# 13 — Physical Modeling Synthesis of Organ Pipes

Research note for Schwellwerk. Date: 2026-12-16. Scope: digital waveguides, jet-drive flute models, reed models, FDTD/CFD/LBM, modal synthesis, commercial physical-model organs (Modartt Organteq, Viscount Physis, and the other makers), realism evidence, cost per pipe, and what it means for a from-scratch VPO.

Conventions: `[n]` refers to the Sources list at the end. Statements marked **(est.)** are my own back-of-envelope estimates, not from a source. Statements marked **(vendor)** are marketing claims.

---

## 1. Summary

1. **Physical modeling of organ pipes exists commercially, and it works.** Modartt Organteq (2019, v2 2023) is a prominent software physical-model organ. Viscount's Physis (marketed since about 2006) is the longest-running hardware product line identified in this research [8][9][14]. Both are real-time, polyphonic, and plausible to experienced reviewers.
2. **It is not yet better than the best samples at "this exact pipe in this exact room".** The only independent professional review found (Sound On Sound, 2023) says Organteq sounds "classy and entirely plausible", but prefers the best sampled organs for "weight and girth" and says bright registrations go "glassy and generic". It prefers Organteq for responsiveness, note endings and variability [4]. Forum consensus is the same [5]. I found **no controlled blind listening test** comparing a physical-model organ to a sampled one. This is a research gap, and possibly an opportunity for Schwellwerk.
3. **The science is lumped-element, empirical, and incomplete.** The jet-drive family (Coltman, Fletcher, Verge/Fabre/Hirschberg, Dequand) predicts limit-cycle amplitude "surprisingly accurately" in some regimes, but the review cautions this may be a "lucky strike" where "different errors … probably compensate each other" [18]. It says a unified jet-drive + discrete-vortex model remains a challenge. Organ pipes (W/h ≈ 4, often turbulent jets) sit in a difficult regime [18].
4. **Full CFD / LES / LBM of a pipe is research-only.** These simulations are vastly more expensive than real-time synthesis; precise wall-clock cost depends on geometry, grid, solver, and hardware, and no source here reports a general cost-per-audio-second figure. Their use is for generating empirical jet models and for validation [22][23][24].
5. **Cost.** A waveguide-class flue pipe model can be lightweight (roughly 60–150 floating-point operations/sample in the illustrative design below, **(est.)**; this is not a measured Organteq/Physis cost). Organteq is nevertheless CPU-heavy: users report 300–400 voices as the limit at low buffer sizes on 2019-class desktop processors [5]. A rank of 61 pipes × several stops × coupling multiplies voice count quickly.
6. **Best synthesis of what is known**: physical modeling wins on *continuous parameters* (wind pressure, tremulant, key-travel, voicing edits, temperament, rank-to-rank interaction, release pitch glide), file size and load time. Samples win on *absolute fidelity to a specific pipe plus its room*. The state of the art that is likely to beat both is a **hybrid**: sampled (or measured) per-pipe spectra, formants and noise, driven by a physically-motivated wind/jet/coupling state machine, with the model fitted per pipe from recordings. Viscount's "Physis Plus" claims exactly this direction via machine-fitted model parameters (MORIS) [9], and the 2018 Gabrielli et al. paper is the open-literature version of the same idea [21].

---

## 2. The physics, briefly (what a model must capture)

### 2.1 Flue pipe as a feedback oscillator

Modartt's own description is the standard one [1]: a flue pipe is a "DC/AC converter". The jet issues from the flue, travels across the mouth with a perturbation that grows by hydrodynamic instability, hits the labium, and the jet–labium interaction acts as an acoustic source at the mouth. The pipe (resonator) stores energy at its resonance frequencies and feeds the acoustic velocity back to the flue exit, closing the loop. A small fraction radiates from the mouth and open end (or just the mouth for a stopped pipe) [1][13].

The classical lumped formulation (Coltman 1968/76 → Fletcher 1979 → Verge, Fabre, Hirschberg et al. 1994–97 → Dequand 2003), as summarised in the aeroacoustics review [18]:

- **Jet transport.** The acoustic velocity at the flue exit launches a transverse perturbation on the jet. The jet's displacement at the labium, at distance W (the cut-up), is approximately

η(W, t) ≈ C · (h / U_j) · u_ac(t − τ) · e^{α W} , with convection delay τ = W / c_ph, c_ph ≈ 0.4–0.5 U_j,

where h is the flue height, U_j the jet velocity, α the spatial growth rate, and C a model-dependent coupling coefficient. This is schematic rather than a universal calibrated equation. For thin jets the linear amplification is roughly exp(2π W f / U_j) [18].
- **Jet-drive (source) term.** The jet-labium interaction is represented as a pair of complementary volume-flow sources (Q_in below, Q_out above the labium, each a distance h from the edge) placed in the mouth plane, driving a pressure difference across the mouth. This is the Fabre–Hirschberg "jet drive" idealisation of Coltman/Elder [18].
- **Nonlinear loss.** Vortex shedding at the labium is modelled as a quasi-steady flow-separation loss (vena contracta factor α ≈ 0.6 for a sharp labium) that saturates amplitude [15][18].
- **Resonator.** A 1-D (or slightly 3-D-corrected) air column with frequency-dependent end corrections, wall losses, and radiation impedance.

Key regime parameters: Strouhal number St = W f / U_j. The lumped jet-drive model is reported good for St < 0.3 and thin jets (W/h < 2); at St > 0.5 the jet breaks into discrete vortices and the model fails [18]. Organ pipes have W/h ≈ 4 and often turbulent jets [18], so the "textbook" model is being used outside its best-validated regime.

### 2.2 Things the pipe does that make it musically interesting (and hard)

From Pykett [13][14], Fabre/Hirschberg [16][18] and Modartt [1]:

- **Pitch and spectrum depend on wind pressure.** Frequency vs pressure is roughly linear in the sustain regime, and a pipe overblows to its octave (open) or twelfth (stopped) at high pressure [14]. Modartt shows pitch in cents and harmonic levels in dB as functions of upstream pressure, and this is the physical basis of the tremulant [1].
- **Mode switching** with cut-up, pressure and pipe scale. Low cut-up → many harmonics; a cut-up too high for the pressure → the pipe jumps up to the octave and sounds "thin and quavery" [13].
- **Anharmonic resonances.** Measured natural frequencies of a real open pipe were 286, 593, 945, 1286, 1648, 2011, 2340 Hz: the 6th resonance sits 17% above the 6th harmonic, ~272 cents sharp. The sound's harmonics are exactly harmonic (phase-locked), so the resonator acts as an asymmetric comb filter on them. End correction at the fundamental was ~31% of pipe length [13]. Pykett argues a 1-D model cannot get this and a 3-D cavity model is needed for end-correction vs scale and cross-section shape [13]. This is a strong argument for fitting resonator responses from measurement rather than computing from geometry.
- **Attack transients** are controlled by the jet formation event (an initial acoustic pulse from unsteady volume flux before the jet even reaches the labium), jet trajectory (jet may *miss* the labium at first, curving outward), and then impulsive vortex shedding followed by a varicose high-frequency jet oscillation. Turbulence destroys coherent structures after roughly 3 periods of the fundamental [16]. The initial overblown mode ("chiff") occurs because the linear growth of higher hydrodynamic modes dominates before saturation [18]. Ears (the side-flaps on pipes) work by raising inertia at the mouth, increasing the initial pulse and forcing a straighter jet trajectory [16].
- **Release transients.** After pallet closure the groove still holds pressure that dissipates through the pipe in tens of ms, and small pipes' pitch can fall by up to ~a semitone before the pipe stops [13][14]. Organteq's early alpha notes that on release "the air jet/pipe interaction breaks and thus allows the pipe to vibrate on its own resonances, producing glitches in pitch" [7].
- **Inter-pipe coupling** (phase-locking/pulling between neighbouring pipes, via common wind or acoustic field) is a real effect that affects the chorus/ensemble sound [14][27]. Viscount claims "more realistic ensemble effect, because all the pipes are playing and resonating together" [8].
- **Wind system dynamics** (regulator resonances, "wind sag", pallet and groove volumes, concussion bellows) are an independent subsystem and can be modelled with electrical analogies [14]. They can be added to *any* synthesis engine, including sample-based ones [14].

### 2.3 What is not known

The 1996 Fabre-Hirschberg-Wijnands paper concludes that flow separation and subsequent vortex shedding at the labium determine amplitude and spectral distribution, and calls for validation in other flue instruments [15]. The CORDIS PIPESOUND final report (Fraunhofer-coordinated, 2006–08) puts it bluntly: process (1), the jet being oscillated by sound, "remains in an elementary stage. Only hypothetical models with many conceptual approximations were proposed." PIPESOUND used CFD of a jet oscillated by sound to fit an empirical jet oscillation model, then showed in synthesis that the model reproduces the strong effect of small flue-geometry changes on the spectrum and the number and pressure ranges of the first/second/third-mode oscillation regimes [22]. That is a validated result, but it demonstrates "empirical model fitted from CFD", not "first principles".

Pykett's critique is useful and fairly harsh [13]: the Navier–Stokes problem is not solvable, so any model is "simplified" and "contains a good proportion of empiricism and heuristics - kludges"; nicking, the physical details of ears, beards, lip shape and lip offset are very hard to put in; the aural richness of real attack transients "still lies somewhat beyond the capabilities of even the best models".

---

## 3. Methods and their cost

### 3.1 Digital waveguide (DWG) models

Smith's digital waveguide idea: model 1-D wave propagation as bidirectional delay lines with scattering at junctions and terminations. The April 2026 JAES overview "Four Decades of Digital Waveguides" (Tablas de Paula, Smith, Välimäki, Reiss) states waveguides are an efficient alternative to general finite-difference schemes, enabling real-time instruments, vocal models and artificial reverb, and also discusses parametric optimisation by classical, evolutionary and neural/differentiable-DSP approaches [20]. Välimäki, Pakarinen, Erkut & Karjalainen's 2006 *Reports on Progress in Physics* review is the standard survey of the whole discrete-time family (mass-spring, modal, wave-digital, finite-difference, digital waveguide, source-filter) [25].

A flue/stopped pipe DWG, in the form explained for lay readers by Pykett [14]: two delay lines (up and down), a reflection at the top (open: inverting and lossy, factor −a with a < 1, stopped: non-inverting), a reflection at the mouth with gain b > 1 that represents jet energy injection, plus loss/dispersion filters for end corrections, wall losses and radiation. This simple model naturally makes odd-only harmonics for a stopped pipe, which is why a practical model needs extra work to reintroduce a small even-harmonic content [14].

A more standard textbook structure (my summary of the usual Smith/Välimäki formulation, consistent with [14][25]):

```
 jet nonlinearity  :  p_src[n] = F( u_ac[n-d], U_j(p_wind), geometry )   (delay d = W/c_ph)
 resonator loop    :  y[n] = H_loss * z^-N * R_top( y[n] + p_src[n] )   (N = round(fs/f0/2)), fractional delay via Lagrange/allpass
 output            :  s[n] = a_m * y_mouth[n] + a_t * y_top[n]  (mouth/top radiation HP filters)
```

Cost **(est.)**: delay line read/write with fractional-delay interpolation (4–8 taps) + 2–3 biquads for loss/dispersion + a nonlinearity (polynomial/table) + a jet delay line ≈ 60–150 flops per sample per pipe. At 48 kHz that is ≈ 3–7 MFLOP/s per sounding pipe. A Skylake-class core achieves ~30–100 GFLOP/s peak with AVX2 on well-vectorised code, so naive scaling would permit some thousands of pipes per core in theory; in practice sample-by-sample feedback loops with a nonlinearity inside the loop vectorise poorly across a single pipe but **vectorise perfectly across pipes** (SoA layout, 8 or 16 pipes per SIMD register, with the same code path). This is the key engineering insight for a software engine: batch pipes by model type and process in lock-step.

Observed reality is higher than the idealised arithmetic suggests because Organteq runs more than the bare pipe loop: noise models, chiff/transient generation, per-pipe voicing parameter handling, mixture and mutation layering, couplers causing duplicate voices (see 4.1), and room convolution [2][5].

### 3.2 Zieliński / Czyżewski era: early waveguide organ-pipe papers

Czyżewski (1996, *Archives of Acoustics* 21(2)) introduced waveguide synthesis as a physical-model approach to organ pipe sound [28]; an AES paper by Zieliński (1996) compared waveguide with mathematical modelling of organ flue pipes and said the waveguide route enables efficient DSP real-time synthesis [30]. I only saw abstract-level summaries of these two, not full texts.

### 3.3 Viscount's patented structure (an actual commercial architecture)

The Viscount/Zinato patent US7442869 (filed 2004, priority 2003, now expired) describes **not** a closed-loop jet model but an *open-loop, source-filter hybrid*. The patent argues that closed-loop nonlinear models make fundamental frequency and phase unpredictable during attack, which it considers undesirable for high-polyphony organs [12]:

- **Block 1: harmonic generator.** A sinusoidal oscillator (a two-state-variable oscillator made robust to real-time frequency changes) with *deterministic* fundamental and phase, with random sample-and-hold pitch jitter updated each period (uniform ± RNDP), a triangular LFO for slow pitch modulation, then a waveshaper (gain → clip to ±CLIP1/±CLIP2, two paths with envelope generators), a short comb filter (delay line + bypass) and an LFO amplitude modulation to produce a rich harmonic series. The output is band-passed at f0 to mix fundamental vs rest [12].
- **Block 2: "aleatory" (noise) generator.** A pseudo-impulsive periodic "RATE" signal derived from the oscillator (the patent notes that the energy of a real pipe per period is concentrated in a short instant at a fixed phase), driving a "NOISE BOX" (FIR delays + feedback + a rate-limiter nonlinearity) whose time-varying resonance produces chiff/cough at the attack [12].
- **Block 3: linear resonator.** A comb-filter feedback loop with delay line (BDELAY), low-pass loss filter, DC-blocking high-pass, an *all-pass filter to make the resonances realistically inharmonic*, loop gain envelope (higher during the attack to accelerate energy build-up), termination sign (+ open, − stopped), and optional all-pass tweak at note-off to emulate the pitch drop of small pipes on release [12].
- The two excitation signals feed the resonator; so the harmonic excitation is *autonomous* of the resonator. The advantage is a priori control of fundamental and phase (stability, tuning; ability to lock to a global phase/tremulant); the cost is that the pipe/jet nonlinear interaction (pitch, amplitude and timbre varying consistently with pressure) must be re-injected by parametrisation rather than emerging.

Pykett's more critical analysis of this patent calls the generator–resonator model *uncoupled* and says it is not a complete physical model of a real flue pipe: the architecture is closer to a source/filter synthesiser with a modelled resonator [13]. This is an informed critique, not a neutral consensus. It is important to distinguish the public patent's particular architecture from Viscount's later Physis/Physis Plus product claims; the proprietary current implementation may differ and is not fully documented in the sources reviewed here. Pykett dates Viscount's commercial physical-modeling entry to about 2006 [14].

The current Viscount marketing describes Physis as "mechanical multi-modal waveguide resonator" with the upper termination as a filter, the lower termination subject to "regressive waves … added to the stimulus with a non linear law", whole thing in feedback, running on up to 8 SHARC DSPs at "hundreds of MHz" and "GFLOPS" [8]. A forum user estimated the Unico series at ~12 GFLOP total for 8 SHARCs, "a hundred times less powerful than a current Intel / AMD processor" (2019) [5]. **(vendor / forum estimate)** This is useful as an *existence proof for cost*: a physical-model organ with thousands of pipes' worth of polyphony ran on ~12 GFLOP in hardware at least from the mid-2010s.

Viscount's later "Physis Plus" adds MORIS ("Multi-Objective Random Iterative Search"), described as a deep-learning/iterative procedure that analyses a real rank and estimates physical-model parameters, which a sound designer then voices [9]. This is a vendor description; it is not an independently verified account of the training method. The Viscount FAQ claims 72 parameters per pipe/rank, including "room temperature, humidity, pipe bore diameter, pipe opening size, and pipe age" [10]. Physis marketing describes variable windchest/air pressure, ensemble effect, variable re-strike attack, no split points, and room modelling by material and humidity [8][10][11].

### 3.4 Modartt Organteq (the principal software reference)

What Modartt tells us [1][2][3][6]:

- "The core synthesis algorithms … are based on the aeroacoustics of organ pipes. The equations of the air jet growing and impacting the labium, the equations of the beating reed, as well as the ones that describe the pipe resonances, are used to synthesise organ pipe sounds." [2]
- Development: three years of research before 2019; "the nonlinear interaction between the vibration of the air in the pipe and the 'exciter' (air jet striking the labium for flue pipes, beating reed for reed pipes)" [6].
- Tremulant is implemented as modulation of the *upstream pressure input* of the model, so pitch, amplitude and spectrum modulation come from the model itself, not a post filter; they explicitly criticise sample-based organs for approximating this with a post-effect [1][2].
- Radiation from pipe ends goes to a "division box" model first, then the room; the main space is convolution reverb with built-in IRs or user WAV IRs; stereo placement and C/C♯ separation are modelled [2][4].
- Per-pipe voicing: volume, detune, brightness, air noise, wind jitter, chiff amount, tremulant sensitivity [3].
- Key, stop and coupler action noises are modelled [3]; SOS notes tracker noise is correctly produced even with no stops drawn [4].
- Footprint 30 MB; loads in seconds [2][4]. 75 stops, >4000 pipes, French Romantic (Cavaillé-Coll) and German Baroque (Silbermann, Tröst, etc.) [2].
- Alpha (2017) release notes: sustain variation from wind fluctuations; release transient where "the air jet/pipe interaction breaks and thus allows the pipe to vibrate on its own resonances, producing glitches in pitch" [7].

What they do **not** publish: discretisation (waveguide? FDTD? modal?), fs, per-pipe cost, jet model equations, resonator parameter fitting. Modartt's broader "Pianoteq" lineage (physical model, modal-based string/soundboard) suggests a modal+nonlinear exciter style, but I found no source that states Organteq's internal structure beyond the aeroacoustic claims, so I will not assert it. Their advanced-parameter set (admittance curves per stop in the pipe-physics page, which plot "admittance" of Gambe, Flute and Bourdon against harmonic positions [1]) strongly implies a **frequency-domain/modal description of the resonator** (admittance peaks, Q), compatible with Pykett's argument that resonator modelling is best done by natural frequencies, amplitudes and Q-factors [13].

The Modartt page's admittance argument is a concrete "design rule" worth keeping: narrow-scale pipes (Gambe) have sharp, closely spaced resonances near the harmonics → rich sound; wide flutes have weak admittance near harmonics → pure sound; a Bourdon lacks admittance at the 2nd harmonic [1].

**Cost evidence (Organteq):** Dec-2019 forum thread [5]: a 2016 quad-core i7 MacBook Pro distorted within one bar of Mulet's *Tu es Petra* (all stops, coupled) until polyphony was cut to 96; another user's 2019 8-core i9-9900K laptop used ~20–22% CPU normally and <40% at effective polyphony ~350; an i7-6700 @ 4.5 GHz chokes around 300–320 voices at buffer 128 (about 400 at 256); one core runs hotter than the others and limits headroom; an early report found duplicated stops (same stop in several divisions) were synthesised multiple times with different tuning layering, costing about 25% in a test (**forum anecdote**, v1 behaviour) [5]. Default max polyphony 512 (user-adjustable), 160 default on a laptop in one report [5]. Sound On Sound (2023) says big chords on big registrations "got all the processing cores rippling away nicely" on an M1 Max [4]. So: ≈ hundreds of simultaneous pipe-voices on a modern consumer CPU. Note "voice" here includes each stop of each note; full organ with couplers is thousands of voices-per-chord if not capped, so voice-stealing/polyphony limits matter (see Implications).

### 3.5 Other commercial entries (what is public)

- **Allen, Rodgers, Johannus, Content, etc.** I did not find primary sources on these makers' technical claims in this session. Pykett's 2009/2012 overview says physical modelling had only recently appeared in digital organs at that time, with Viscount as the early commercial example; most products then were sample-based, with additive synthesis also present [14]. **Gap: no primary-source evidence gathered for Rodgers/Allen/Johannus/Content; do not infer their current architecture from this older overview.**
- **Pykett's own "Prog Organ"** is a VPO project hosted on the same site [13] (link seen in the nav), not investigated.

### 3.6 Finite-difference / CFD / LES / LBM

- **Skordos (MIT, 1995)** simulated flue pipes, including a soprano recorder, with lattice-Boltzmann on parallel distributed workstations; acoustic signals "show good agreement with physical measurements" [24].
- **Miyamoto, Ito, Iwasaki et al., Acta Acustica 99 (2013) 154–171:** compressible LES of 2-D and 3-D flue-organ-pipe-like instruments, sound generation analysed through the vorticity field [23].
- **Yokoyama et al., JASA 2015:** DNS of fluid–acoustic interaction in a recorder with tone holes using compressible Navier–Stokes [26].
- **PIPESOUND** used CFD of an oscillated jet to produce an empirical jet model, and then used it in time-domain physical-model synthesis [22].
- Practical status: these methods are research tools, vastly more costly than real-time synthesis at audio-relevant spatial resolution. Their value for Schwellwerk is **offline**: generate datasets for fitting a reduced model, or validate a reduced model's attack behaviour against a high-fidelity numerical reference for geometries that cannot be measured. No universal simulation-time/audio-time ratio is claimed here.

### 3.7 Reed models

An organ reed pipe is not one uniform model class: free reeds (e.g. Vox Humana-like structures) and beating reeds (tongue striking or nearly closing against a shallot) have different nonlinear boundary conditions, while resonators range from cylindrical to conical and can include resonators of different lengths and shapes. A reduced model can represent the reed tongue as a mass–spring–damper with nonlinear contact/flow area, coupled to a bore/resonator waveguide; the resonator is comparatively well understood, while the reed/shallot flow and collision determine the hard nonlinear excitation. Clarinet physical-model research is relevant methodologically, but its player-controlled reed and tone holes are not identical to organ reeds, so transfer requires validation. Modartt explicitly says Organteq includes beating-reed equations and Organteq 2 improved loud-reed rattle [2][3]. Pykett argues organ reed pipes are simpler than clarinets in some respects—fixed wind pressure, no player embouchure and no tone holes—but still identifies a separate excitation/resonator mechanism [14]. I found no sufficiently detailed primary organ-reed simulation paper in this search to support quantitative cost or fidelity claims.

### 3.8 Modal synthesis

Modal synthesis represents the resonator as a sum of damped sinusoids (frequency ω_k, damping σ_k, gain per mode), each a 2nd-order resonator (one biquad, ~5 flops/sample (est.)). It is the natural way to represent the *measured admittance* of an organ pipe, including its anharmonic resonances (Table 1 in [13]: 7 modes get you to ~2.3 kHz). Modal resonators are cheaper per mode than a DWG with high-order loss filters when only a handful of modes matter (open pipe up to ~5 modes). They are also straightforward to fit from a measured impulse response/admittance, which is the natural pipeline for a per-pipe fitted model, and they allow the per-mode time-varying changes needed for the "pipe responds to pressure" behaviour. The disadvantages: nonlinear-in-the-loop (jet) coupling requires the modal states to be summed back to a mouth velocity every sample (a dot product over modes), and high-pitched pipes with many modes below Nyquist are costlier than a short delay line. The Välimäki et al. review places modal synthesis among the standard discrete-time families [25]. I did not find a published organ-specific modal real-time model besides what is implied by Modartt's admittance diagrams [1].

---

## 4. Realism: what evidence exists

### 4.1 Independent reviews and user reports

- **Sound On Sound, "Modartt Organteq 2", Dec 2023 (Robin Bigwood)** [4]: "almost always sounds classy and entirely plausible"; "naturalistic animation" from Wind Jitter and Air Noise; mechanical noises good. Compared with the best sample sets: sampled organs preferred for "inspiring weirdness of some individual stops", for "real weight and girth" and for preserving each stop's character when many bright stops and mixtures are combined; Organteq tends to "glassy and generic" bright registrations. But Organteq "frequently feels more responsive and alive to the touch", and "note endings in particular invariably sound natural and convincing, where in some sample sets they can be sluggish and give the game away with a woeful lack of variety". Cons: "not as much timbral scope as some sample-based competition".
- **Modartt forum (2019)** [5]: a user's summary: if sampling is done well, "very realistic" and captures "that particular place", while dry/semi-dry samples are "not as satisfying" and Organteq without reverb gives "a better or comparable result". Others say Hauptwerk wet samples carry the room, Organteq is dry plus reverb; Organteq polyphony is CPU-limited [5]. (Forum users of a vendor's own forum are not neutral.)
- **Colin Pykett (2009, 2013, 2017)** [13][14] is the most careful sceptic: the organ is "inexpressive" relative to orchestral instruments; sampled and additive digital organs already capture the near-invariant pipe sound; small speech variations (wind pressure, coupling, valve opening) "can already be simulated" without a physical model; "physical modelling is another way to do the job rather than an intrinsically better one" [14]. For simulating *a particular pipe at a particular position*, sampling beats modelling; modelling is better for "a wider range of pipes approximately" and for flexible listening position and parameters [13].

### 4.2 Listening-test literature

I searched for blind/ABX/MUSHRA tests of physical-model organs vs sampled organs and **did not find any**. Related studies found:
- Gabrielli, Tomassetti, Squartini, Zinato, Guaiana (arXiv 1809.05483, 2018/19): multi-stage parameter estimation (deep-learning first estimate, then heuristics and stochastic optimisation on psychoacoustic cost functions) for a pipe-organ physical model, with *subjective listening tests* to assess the matched sounds [21]. The authors include Viscount's Zinato (the patent inventor) and Guaiana, so this is effectively industry research.
- Canfield-Dafilou & Katz (2023): listening test on realism/plausibility of pipe-organ *auralization* (room), not synthesis type [29].
- Kostek & Kaczmarek (1992): listening tests on computer-modelled pipe sounds from spectral-envelope polynomial approximations (seen via search summary only).
- Vendor claims such as Viscount's "indistinguishable from a traditional wind-powered instrument" [11] are marketing, with no cited test.

**Conclusion:** Evidence of realism relative to samples is anecdotal. A rigorous blind test comparing Organteq/Physis to modern sample sets (dry and wet), per register (flute, principal, string, reed, mixture, full organ), would be a publishable result and would also tell Schwellwerk which categories are safe to model.

### 4.3 Where physical models are credible vs weak (synthesis of evidence)

| Aspect | Physical model | Samples |
|---|---|---|
| Steady-state timbre of a *specific* pipe | approximate (resonator/jet kludges) [13] | exact |
| Timbre continuity across compass, no split points | good [8][10] | needs many samples/ interpolation |
| Pressure, tremulant, wind sag: coupled pitch+amplitude+timbre | native [1][8] | approximated with post-effects |
| Repeat-note / re-strike attack variation | native, variable [2][8] | few alternates, round robin |
| Release pitch glide, decay variation | native, modelled [7][14] | captured only if samples include it; usually fixed |
| Inter-pipe coupling and ensemble | possible, mostly marketing so far [8][14] | usually absent |
| Reeds: "rattle", full-organ blend | improved in Organteq 2 [from press release, ref 6 is v1; v2 release notes in 3] | exact |
| Bright mixtures, tutti "weight" | weaker per SOS [4] | stronger |
| Odd historical stops, "weirdness" | limited to model family [4] | unlimited |
| Room | dry + IR convolution [2][4] | wet samples include real room; dry possible with tail trimming |
| Memory / load | ~30 MB, seconds [4] | up to tens of GB [2] |
| CPU | high per voice [5] | low per voice (memory-bound) [5] |
| Voicing edits | any parameter, per pipe [3] | gain/EQ/tuning only |

---

## 5. State of the art, 2025-2026

- **Academic:** Digital waveguides are celebrated in a four-decade review (JAES 2026; arXiv Apr 2026) with differentiable-DSP and neural parameter optimisation recommended as the modern fitting tool [20]. Organ-specific physical modelling research has been mostly dormant since about 2010 (Fabre/Hirschberg line, PIPESOUND 2006–08, Miyamoto 2013, Gabrielli 2018). I found no 2025–26 organ-pipe-specific physical-modelling paper in this session; the closest is general (differentiable DSP, DWG optimisation) [20].
- **Commercial:** Organteq 2 (2023) added German Baroque stops, "enhanced sound engine", per-pipe voicing, improved chiff and reed rattle [3]. Pianoteq 9 was reviewed April 2026 (Modartt) which shows the company's physical-model engine remains actively developed [from SOS sidebar in 4]; I did not find details of a 2025–26 Organteq release. Viscount Physis+ (announced July 2024) adds ML-fitted model parameters and a "hybrid" configuration for combining with real pipes [9].
- **Industry convergence:** Viscount explicitly describes machine-assisted fitting of model parameters from rank recordings (MORIS [9]); the Gabrielli paper [21] studies automated estimation for an acoustic physical model. Modartt describes a physical model and voicing controls, but the reviewed sources do not establish whether its production pipe parameters are machine-fitted or hand-fitted [2][3]. The convergence toward fitting is consistent with the documented difficulty of mapping physical parameters to sound [13][18].

---

## 6. Implications for Schwellwerk

1. **Do not bet the product on pure first-principles synthesis.** The jet physics is not predictive enough; every successful product ends up fitting parameters to recordings. If the goal is "10× better" than Hauptwerk/GrandOrgue in *realism*, the baseline to beat is recorded real pipes in real rooms, and a model fitted to those recordings is by construction an approximation of them. Where physical modelling can credibly beat samples is **dynamics**, not statics.
2. **Hybrid architecture is the recommended direction** (an architectural judgement, not a sourced fact):
   - **Per-pipe recorded or measured "spectral/transient signatures"** (noise spectrum, formants, chiff, steady harmonic envelope, release tails) = sample-grade fidelity for the specific pipe.
   - **A physically-motivated dynamic layer** that is *shared across pipes*: wind-chest pressure state (stops drawn, pallet size, groove volume, regulator dynamics [14]), tremulant as pressure modulation, pitch-vs-pressure and timbre-vs-pressure maps per pipe (measured once from recordings at 2–3 pressures, then interpolated), pitch pulling by neighbouring pipes [14][27], release pitch glide [13][14], attack-time variation tied to key-travel and pallet opening speed.
   - The pressure→(pitch, amplitude, harmonic tilt) map is cheap to evaluate (a few multiply-adds per partial or per band) and is exactly what Modartt cites as the failing of sample organs [1]. It can be applied to a *sampled/additive* pipe voice (Pykett notes the wind model is independent of the synthesis engine [14]) without running a nonlinear jet loop.
3. **Capture protocol implication.** To fit pressure dependence, record each pipe (or a sparse subset, then interpolate) at several wind pressures (organ builders can usually vary regulator pressure; foot-hole changes also shift the operating point [13]). Also capture release at different pallet closing speeds, and the true onset with the actual action. This yields data nobody in the sampled-VPO world currently collects.
4. **If a physical model is built anyway (for the dynamic layer or for synthesised stops):**
   - Prefer **waveguide + modal-resonator hybrid** with a jet-drive nonlinearity; resonator parameters (frequencies, Q, amplitude of ~6–10 modes, plus end-correction dispersion) fitted from recordings or measured admittance per pipe, as the anharmonic resonance structure cannot be derived from simple geometry [13].
   - Use jet-delay-based excitation with St-dependent mode switching so that chiff/overblow emerge from pressure and key-opening speed [16][18]. Add a turbulence/noise stage whose level depends on jet velocity.
   - **SIMD across pipes**: store state per pipe in SoA, process 8–16 pipes per vector instruction with identical control flow; keep branches out of the sample loop. Sort active voices by model type each block.
   - Make the tremulant and wind-sag inputs to the model a *per-windchest scalar signal at control rate* (e.g. 1–4 kHz) interpolated to audio rate, so one wind model drives thousands of pipes cheaply.
   - Voice budget: Organteq users report ~300–400 active voices as a practical limit at low latency on 2019 consumer CPUs [5]. A sample-based engine in the same period handled more concurrent voices per core but with large memory. Schwellwerk should plan a **voice-reduction strategy** (merge duplicate pipes across couplers/divisions so that the same physical pipe sounds once, per [5]; fade out inaudible voices by masking; reuse unison pipes of the same rank speaking from multiple keys).
5. **Exploit what models do uniquely well, and make them user-visible:** per-pipe voicing (like Organteq's seven parameters [3]), temperament/pitch changes without resampling artefacts, voicing the model to a different room, exact re-striking behaviour, full pressure dynamics. These are strong usability differentiators over Hauptwerk/GrandOrgue.
6. **Reeds.** Beating reed + conical or cylindrical resonator is the more tractable case (clarinet-lineage models, Pykett says "there is little room for arguments and excuses" given clarinet models from 40 years ago [14]). Reed rattle, brightness and the reed-tongue's nonlinear collision are a good place to use a true physical model, even if flue pipes are sample-based. Organteq 2 specifically improved "the rattling sound of the loud reed pipes" [from 3 press release], supporting this as an area of fast progress. I did not retrieve primary papers on reed-pipe physical models in this session (Pelorson/Hirschberg/Guillemain/Kergomard names appeared only in a query, not in sources), so this recommendation rests on Pykett's argument [14] and Modartt's results [2][3].
7. **Rooms** are a separate problem (convolution, wet sampling, or measured IRs). Organteq goes dry + IR [2], Viscount models "stone/wood/brick/plaster" and humidity [11]. For Schwellwerk, per-pipe radiation directivity (stopped vs open pipes act as monopole vs dipole [13]) plus a measured room is better than either.
8. **Validation plan.** Build a blind-test harness early: sampled recording vs hybrid-model vs pure-model re-synthesis of the same pipe/chord at matched loudness. This also fills the literature gap in section 4.2 and gives an objective metric for "10× better".

---

## 7. Open questions

1. What is Organteq's actual discretisation (DWG, modal, FDTD)? Modartt does not say; is there any patent or conference talk? (Not found in this session.)
2. Is there an independent blind listening test of Organteq or Physis vs a good sampled VPO? Not found. Who could run one (a conservatory or organist society)?
3. How much of the audible "life" in Organteq/Physis comes from true nonlinear interaction vs. from jitter/noise injection plus pressure modulation? (Pykett argues these effects "can already be simulated" by sampling and additive synthesis [14]; Viscount's own patent is an open-loop source-filter design [12]; this question determines whether a full nonlinear jet loop is worth its cost.)
4. What are the true per-pipe flop counts of Organteq/Physis? Only forum-derived CPU measurements exist [5].
5. Can differentiable DSP/neural fitting [20] reliably estimate jet-drive + modal-resonator parameters from a short recording of one pipe, including attack? The Gabrielli work [21] indicates progress but is a Viscount-affiliated result.
6. Can inter-pipe coupling be made cheap and audibly useful? Real pipe synchronisation is well studied experimentally [27] but a scalable model for thousands of pipes is not documented in the sources I read.
7. What is the best way to include real room reverb? The SOS reviewer noted Organteq's built-in soundstaging is less advanced than Pianoteq's virtual-miking scheme and that multi-output routing is the mitigation [4].
8. Is a GPU (compute shader) path attractive for batch pipe processing? Highly parallel, but real-time latency and driver issues are untested here.
9. Release/attack behaviour on mechanical vs electric actions: models need key *position* streams, not MIDI velocity [13]. What controller hardware would give Schwellwerk this (continuous key sensors)? This is a distinctive usability opportunity.

---

## Sources

[1] Modartt — Organteq physical modeling (organ pipe physics, admittance, pressure dependence, tremulant). https://www.modartt.com/organteq_physical_modeling
[2] Modartt — Organteq 2 features (aeroacoustic synthesis claims, 30 MB, per-pipe voicing, tremulant, division boxes, reverb). https://www.modartt.com/organteq_features
[3] Modartt — Organteq 2 overview (physically modelled; chiff, action noises, per-pipe parameters). https://www.modartt.com/organteq_overview ; and Organteq 2 press release, 27 Sep 2023: https://www.modartt.com/data/download/press/press_release_2023_09_27.pdf
[4] Robin Bigwood, "Modartt Organteq 2", Sound On Sound, Dec 2023. https://www.soundonsound.com/reviews/modartt-organteq-2
[5] Modartt user forum, "Hauptwerk and Organteq comparison?" (CPU/polyphony reports, Dec 2019). https://forum.modartt.com/viewtopic.php?id=6992
[6] Modartt press release, 27 Nov 2019 (Organteq v1: three years of research, nonlinear jet/reed interaction). https://www.modartt.com/data/download/press/press_release_2019_11_27.pdf
[7] KVR Audio, "Modartt releases Organteq Alpha" (Dec 2017). https://www.kvraudio.com/news/modartt-releases-organteq-alpha---physically-modelled-pipe-organ-free-39599
[8] Viscount International, "Physis technology". https://www.viscountinstruments.com/about-us/technology/physis-tecnology/
[9] Viscount International, "Physis Plus" (MORIS parameter estimation). https://www.viscountinstruments.com/about-us/technology/physis-plus-tecnology/
[10] Viscount North America FAQ (72 parameters, no split points). https://viscount-organs.com/frequently-asked-questions/
[11] Viscount, "Pipe Organ: An Intro To Our Physis Technology". https://viscount-organs.com/an-intro-to-our-physis-technology/
[12] C. Zinato / Viscount, US Patent 7,442,869 B2, "Method and electronic device used to synthesise the sound of church organ flue pipes by taking advantage of the physical modeling technique…". https://patents.google.com/patent/US7442869
[13] Colin Pykett, "The physical modelling of organ flue pipes - a complete picture" (2013, rev. 2017). https://colinpykett.org.uk/complete-physical-modelling.htm
[14] Colin Pykett, "Physical Modelling in Digital Organs" (2009, rev. 2012). https://colinpykett.org.uk/physmod.htm
[15] B. Fabre, A. Hirschberg, A.P.J. Wijnands, "Vortex shedding in steady oscillation of a flue organ pipe", Acta Acustica 82 (1996). https://research.tue.nl/en/publications/vortex-shedding-in-steady-oscillation-of-a-flue-organ-pipe
[16] M. Verge, B. Fabre, W. Mahu, A. Hirschberg et al., "Jet formation and jet velocity fluctuations in a flue organ pipe", JASA 95(2), 1119 (1994). https://pure.tue.nl/ws/files/113004341/1.408460.pdf
[17] M.-P. Verge, "Aeroacoustics of confined jets, with applications to the physical modeling of recorder-like instruments", PhD thesis, TU Eindhoven, 1995. https://doi.org/10.6100/ir445111
[18] B. Fabre et al., "Aeroacoustics of Musical Instruments" (review chapter; lumped models, jet-drive, discrete vortex). https://www-fourier.univ-grenoble-alpes.fr/~faure/enseignement/musique/documents/chapter_3_production_of_musical_sounds/Instruments/1996_Aeroacoustics_of_Musical_Instruments.pdf
[19] B. Fabre, A. Hirschberg, "Sound production in flue instruments: A review", JASA 105 (1999) (abstract only seen). https://doi.org/10.1121/1.426328
[20] P. Tablas de Paula, J.O. Smith III, V. Välimäki, J.D. Reiss, "Four Decades of Digital Waveguides", JAES 74(7-8), 2026; arXiv:2604.12878. https://arxiv.org/abs/2604.12878
[21] L. Gabrielli, S. Tomassetti, S. Squartini, C. Zinato, S. Guaiana, "A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation", arXiv:1809.05483. https://arxiv.org/abs/1809.05483
[22] CORDIS, "Final Activity Report Summary — PIPESOUND (Physical Model of the Sound Generation in Flue Organ Pipes)", FP6 project 21505. https://cordis.europa.eu/project/id/21505/reporting
[23] M. Miyamoto, Y. Ito, T. Iwasaki et al., "Numerical study on acoustic oscillations of 2D and 3D flue organ pipe like instruments with compressible LES", Acta Acustica 99 (2013) 154–171. https://kyutech.repo.nii.ac.jp/record/4644/files/AAUA99_154.pdf
[24] P.A. Skordos, "Modeling flue pipes: subsonic flow, lattice Boltzmann, and parallel distributed computers", MIT PhD thesis, 1995 (AITR-1527). https://dspace.mit.edu/bitstream/1721.1/36534/2/32890577-MIT.pdf
[25] V. Välimäki, J. Pakarinen, C. Erkut, M. Karjalainen, "Discrete-time modelling of musical instruments", Rep. Prog. Phys. 69 (2006) 1–78. https://www.ece.uvic.ca/~bctill/papers/numacoust/V%c3%a4lim%c3%a4ki_etal_2006.pdf
[26] T. Yokoyama et al., recorder DNS, JASA 138(2) 2015 (pdf archive link seen via search). https://ec.me.tut.ac.jp/yokoyama/pub/2015/_pdf_archive_JASMAN_vol_138_iss_2_858_1
[27] "Synchronization of organ pipes: experimental observations and modeling", arXiv:physics/0506094. https://arxiv.org/pdf/physics/0506094
[28] A. Czyżewski, "Waveguide synthesis of organ pipe sound", Archives of Acoustics 21(2), 131–147 (1996). https://acoustics.ippt.pan.pl/index.php/aa/article/view/986
[29] Canfield-Dafilou & Katz, "Comparing Virtual Source Configurations for Pipe Organ Auralization" (HAL, 2023). https://hal-cea.archives-ouvertes.fr/IJLRDA-LAM/hal-04306196v1
[30] AES E-Library entry on waveguide vs mathematical modelling of organ flue pipes (Zieliński, 1996; abstract only). https://www.aes.org/e-lib/browse.cfm?elib=7602
