# 08 — Pipe-to-pipe interaction: synchronization ("Mitnahme"), coupling, chorus

Research note for Schwellwerk on pipe synchronization, wind-chest and radiated-sound coupling, sample-based differences, and real-time simulation.

Convention: `[n]` cites the Sources list. Anything marked **(inferred)** or **(my derivation)** is my own reasoning and not a statement from a source.

---

## 1. Summary

1. **Real flue pipes are self-sustained (limit-cycle) oscillators**, and two such oscillators that stand close together and are tuned close together *lock*: they adopt one common frequency and a fixed phase relation. Organ builders call this *Mitnahme* ("take-along"), Rayleigh described it in 1882, and it is well described by classical synchronization theory (Adler equation, Arnold tongue, saddle-node bifurcation) [1][2][3][4][5].
2. **The lock is mediated mainly by the radiated acoustic field acting on the jet ("air sheet") at the mouth**, with a propagation delay and 1/r (far field) or 1/r² (near field) attenuation. Wind-supply coupling (shared pressure) is a separate, slower, mostly *amplitude/pitch-shift* mechanism [1][3][4][5][13].
3. **Locking is audible and musically relevant:** two pipes at nominally slightly different pitch can "speak in absolute unison" [1]; at zero detuning the fundamentals of two adjacent equal pipes lock in *antiphase* and largely cancel in the far field (≈6 dB drop for equal sources in a loudspeaker analogue [2]; strong drop for pipe pairs [1]) while the 2nd harmonic is in phase — an audible "dominance of the octave" [1]. Builders place pipes to avoid or exploit this (e.g. split pedal towers C/C♯ [13]).
4. **Octave and low-integer-ratio pairs can lock too.** A pipe is most easily entrained by sound at its *second resonance* [9]; two khaen pipes an octave apart (251.95/503.91 Hz) merge their beating 503.5/505.9 Hz partials into one frequency as blowing pressure rises [10]. This is the same mode-locking mechanism Fletcher derived for modes within one instrument [11][12].
5. **A bank of independent samples has none of this.** Samples add linearly. Real pipes can pull each other in pitch, lock phase, change beating as locking sets in [17], and share wind. Existing VPOs approximate tuning variation and wind interaction [14][15]; one sample-set producer has added a *dynamic pipe-coupling* effect [17].
6. **It is cheap to simulate.** The dominant physics reduces to a *phase* equation per pipe, `dφ_i/dt = ω_i + Σ_j K_ij·sin(φ_j − φ_i − α_ij)`, on a **sparse, geometry-derived graph** (same wind channel / nearby / |Δf| within a few Hz), updated at block rate (~100–700 Hz) and applied as a tiny playback-rate and playhead-offset correction to sampled pipes. Computing cost is negligible next to sample playback and convolution (**my estimate**, §6).
7. **The chorus effect** is not detuning *per se* but random, independent amplitude modulation of each partial caused by beating, with modulation bandwidth proportional to partial number (Dolson via [22]). This gives a clear spec for what the unison/mixture model must reproduce, and why static per-pipe detuning (even if random) gives a "static, thin" sound [17].

---

## 2. Physics of a single pipe as an oscillator (the minimum needed)

Abel et al. describe a flue pipe as a damped linear resonator (air column) that controls the periodic energy supply of an air jet: a pressure perturbation travels along the resonator, is reflected, returns after time *T*, and phases the next jet oscillation; steady state is a limit cycle [1]. Energy comes from the wind system; losses are internal dissipation and radiation. The "negative resistance" is the jet; feedback is the jet/air-column boundary condition [1].

The reduced model that fits experiment is van der Pol-like:

```
x'' + ω0² x − μ[ x' − f'(x) ] = 0 ,   f(x) = (γ/3)·x³            (Sawicki [5], eq. 1–2)
```

with limit-cycle amplitude |A|² = 4α/β in the unforced van der Pol form `f(x)=αx − βx³/3` [1]. Abel/Ahnert/Bergweiler reconstructed the pipe's equation of motion directly from a recorded pressure signal by nonparametric polynomial regression (3rd order) and found coefficients strikingly close to van der Pol (dominant terms: linear restoring force and `x²ẋ` nonlinear damping) [2]. The reconstructed model reproduced harmonic positions and ratios of the real pipe's spectrum [2].

Key property for us: **near the limit cycle the amplitude is slaved and the *phase* is a free, neutrally stable variable**. Any perturbation can shift phase without cost; this "adjustment of phase … is exactly what we understand as synchronization or mode-locking" [1]. Hence phase-only (Adler/Kuramoto-type) models are legitimate, with amplitude as a second-order correction.

Also: the spectrum is not a sum of free modes. Fletcher showed that because the jet/reed drive is nonlinear, slightly inharmonic resonator modes get *pulled into exact harmonic relation and locked in phase* ("mode locking"), favoured by near-harmonic modes, large mode amplitudes and large nonlinearity [11][12]. This is why pipe waveforms repeat exactly, and why a real pipe's harmonics are phase-slaved to its fundamental — the same mechanism that makes two nearby pipes lock.

---

## 3. Synchronization between pipes: experimental facts

### 3.1 Qualitative picture

- Rayleigh (*Theory of Sound* / "On the pitch of organ-pipes", 1882): pipes side by side of the same pitch may "speak in absolute unison in spite of inevitable small differences" and nearly silence each other [1][2]. Bouasse later made detailed amplitude measurements [1].
- Organ builders knew it empirically ("Mitnahmeeffekt"); Angster/Angster/Miklós (AES 1993) analysed it heuristically, Stanzial/Bonsi/Gonzales (ISMA 2001) modelled it with two coupled oscillators without specifying the physical coupling [1][3].
- Alexander Schuke Potsdam Orgelbau supplied the pipes for the Potsdam work and notes that builders arrange pipes within a register to avoid it [1][2][8]. The same effect has a positive side: it can stabilise pitch, and a negative side: sound attenuation by destructive interference, "particularly observed in the prospect (façade) pipes" [5].

### 3.2 Adler equation, plateau, saddle-node

For a driven or coupled oscillator the slow phase difference φ obeys the Adler equation

```
φ' = Δω + ε·q(φ),   q(φ) = sin φ         (Abel 2006 [1], eq. 7)
```

Locking occurs for |Δω| ≤ ε; plotted as observed frequency difference Δν vs. detuning Δf, one sees a flat **plateau Δν = 0** and a **square-root approach** at the edges: `|ΔΩ| ≈ √(ε|q''(φ_max)|(Δω − Δω_max))` (saddle-node bifurcation). Near the edge the phase sits for long epochs near φ_max and then makes a quick 2π *phase slip* — i.e. "strongly nonlinear beating" with non-sinusoidal beat envelope [1]. Inside the plateau the relative phase sweeps through an interval of π as detuning goes across it ("from φ0 − π/2 to φ0 + π/2") [1][2].

Measured with a miniature Schuke organ [1]:
- Two stopped pipes (E3/F3 range, f ≈ 170.1 Hz fixed; other pipe detuned in steps), wind 160 Pa mean (σ = 6 Pa in the foot), Re ≈ 435, anechoic chamber. Clean plateau, saddle-node edges confirmed.
- Fundamental amplitude at the microphone drops sharply at Δf = 0 → **antiphase lock**, consistent with monopole superposition `A = 2A0/r·(1 + cos φ0)` and **ruling out "oscillation death"** (jet quenching) as the explanation of Rayleigh's near-silence [1].
- Higher harmonics are slaved: the relative phase of harmonic n spans `n(φ0 − π/2 … φ0 + π/2)`. At Δf = 0 the 2nd harmonic is therefore *in phase* (octave dominance); at the plateau edge it is in antiphase and cancels. Measured amplitude of the 2nd harmonic follows this (with deviations because pipes are not ideal monopoles) [1].
- Distance sweep with fixed 0.7 Hz detuning: at large distance the spectrum is two sharp ~0.1 Hz-wide peaks plus beating; closer, the peaks merge into a broad **"hump" ≈1 Hz wide** (about 10× wider) with beat peaks riding on it; closer still (≈10 mm) one sharp locked line. Time signals: 10 mm locked (constant amplitude), 15 mm intermittent bursts at irregular times, 25 mm beating with quick phase slips [1]. The hump is *not* explained by plain oscillator theory; candidate causes are wind noise, jet-vortex fluctuations, or critical fluctuations near the bifurcation [1]. **This broadband "intermittent" regime is probably the most musically relevant: it is the regime of a slightly out-of-tune but nearby unison.**

### 3.3 Pipe vs. loudspeaker; how weak a signal suffices

- Pipe (686 Hz, wooden stopped) driven by a loudspeaker: lock persists over **three decades of driving amplitude (+10 dB to −50 dB relative to the pipe)**; the plateau edge grows linearly with coupling (Arnold tongue); resolution limited to ~0.1 Hz because wind pressure 700 ± 9 Pa gives ±0.1 Hz frequency jitter, and "below [that] noise destroys synchronization" [2].
- Equal SPL: 6 dB drop at antiphase; with the loudspeaker 10 dB louder the pipe acts as an additional Helmholtz-like resonator (re-emitting the speaker tone with ~π phase shift), deepening the gap to 15 dB [2]. **(inferred)** this means *silent* neighbours on a chest are passive absorbers/re-radiators of the sounding pipes — an effect baked into single-pipe recordings only in the idle-neighbour configuration.
- Earlier loudspeaker experiment [1]: pipe at 168.3 Hz, speaker swept from 165.8 Hz in 0.1 Hz steps every 40 s at equal SPL (81.5 dB), plateau Δν ∈ (−0.3, 1.1) Hz — i.e. asymmetric (the plateau need not be centred on the pipe's own frequency). Phase moves 0 → π across the plateau; φ0 = π/2 at zero detuning [1].
- Measuring the *infinitesimal phase response curve* (iPRC) with sine and pulse forcing shows that sound matching the pipe's **second resonance** entrains it most effectively; this is attributed to the pipe's open end [9]. Practical consequence: the strongest lockers of a pipe are sources near f0 *and* near 2·f0 (octave partner).

### 3.4 Distance dependence; delay; near- vs far-field coupling

Fischer/Bergweiler/Abel and Fischer/Bader/Abel (JASA 2016) did the cleanest distance experiment: identical stopped pipes at 720 Hz (λ ≈ 0.48 m), P1 fixed, P2 stepped over 680–760 Hz (0.5 Hz steps), pipe separations d = 1, 10, 30, 50, 75, 100, 200, 300, 400 mm, microphone 1 m away on the midplane [3][4]. Findings:
- The **Arnold tongue has strongly curved, non-monotonic boundaries** in (d, Δf), unlike the straight tongue for pipe+loudspeaker; this is typical for delay-coupled systems [3][4].
- A model of two van der Pol-type jet oscillators with *coupling ∝ 1/d × delayed phase* reproduces the tongue in the far and intermediate field; in the near field (small d) the 1/r law fails and 1/r² behaviour is expected [3][4].
- Model: `ξ1'' − μ1(1 − β1ξ1²)ξ1' + ω01²ξ1 = C1 ξ2'` (and symmetrically), with `C_i = C_em · C_trans · C_in` (emission × propagation × input to jet), propagation `p2(x1,t1) = p2(x2,t2)/d · e^{i(k2·d − ω2·τ)}`. The coupling acts through the *velocity* of the partner jet [3].
- CFD of two coupled pipes (compressible Navier–Stokes) gives phase differences ≈ 29–36° at zero-crossings consistent with theory [27].

Sawicki (2025) analysed delay-coupled van der Pol oscillators analytically [5][7]:

```
x_i'' + ω_i² x_i − μ[ x_i' − f'(x_i) + κ(τ) x_j(t − τ) ] = 0           (eq. 1)
ω1² = ω2² + μΔ                                                          (eq. 3)
```

Averaging gives amplitude and phase equations, with ψ = φ1 − φ2:

```
ψ' = −Δ + κ [ (R1/R2) cos(ψ − τ) − (R2/R1) cos(ψ + τ) ]               (eq. 8)
```

**(my derivation)** For equal amplitudes R1 = R2 this is `ψ' = −Δ + 2κ·sin τ · sin ψ`, i.e. an Adler equation whose effective coupling is `2κ·sin τ` where τ is the *propagation phase* (ωd/c). Consequences: locking range |Δ| ≤ 2κ|sin τ| (vanishing whenever d is a whole number of half wavelengths and changing sign in between), and at Δ = 0 the antiphase state is the stable one for small τ > 0. This matches the paper's statements that ψ = π is stable and ψ = 0 unstable at small delay, that in-phase/antiphase modes correspond to sound enhancement/cancellation, and that stability is periodic in τ with period π with bistability near τ = 0, π [5].

Further results from [5]: the synchronized frequency at Δ = 0 is `ω_s² = 1 ± μκ cos(ω_s τ)` (+ antiphase, − in-phase), i.e. **locked pipes shift pitch slightly depending on separation and mode** (pitch pulling); coupling strength should be `κ(τ) = κ1/τ² + κ2/τ` (near field + far field); and for separations below ~5 cm the oscillator model overpredicts the plateau width vs. experiment, so near-field coupling needs refinement. Different initial conditions can land in different (in-phase/antiphase) states → **multistability** [5][7].

Pitch pulling in numbers: the Hauptwerk guide gives a rule of thumb that a ~3.2 % drop of pipe flow gives ≈3.3 % of a semitone (~3.3 cents) pitch drop for a diapason [16]. The 2006 experiment reports an approximately 1 Hz-wide *spectral hump* near the locking transition, not a universal 1 Hz locking plateau; its figures show the locking width depends on spacing and setup [1]. For scale, 1 Hz at 170 Hz is 10.2 cents **(my arithmetic)**, but this is not a general prediction for real-organ Mitnahme. The 720 Hz distance experiment likewise reports a distance-dependent Arnold tongue rather than one fixed width [3][4].

### 3.5 What actually couples: acoustics vs. jet aerodynamics vs. wind

- Abel et al.: two possible couplings — acoustic pressure at the mouth and the aerodynamic wind field of the neighbour (which can "literally blow away" an adjacent vortex); experiments establish that the acoustic field is *sufficient* for locking; the wind-field contribution is open [1]. Lighthill's analogy suggests turbulent vortex-street coupling is of lower order [2].
- The pipe radiates from its mouth and open end, which act as **monopole-like sources** (mouth much stronger) [26] — justifying 1/r spherical-wave models for the coupling [3].
- Wind-chest coupling: pipes on one chest share supply. If supply is weak or unsteady, simultaneous use of several large flue pipes shifts pitch slightly; builders therefore split the pedal into C/C♯ towers so semitone neighbours don't interact in chromatic bass lines [13]. Pykett (via Craftsman): flue pipes get *sharper and louder* with pressure rising, *flatter and quieter* when it falls; Fisk: almost no historic organ has a "perfect" wind [19]. Carlsson's Chalmers thesis simulated and measured pallet-box and tone-channel transient pressures; wind-trunk length dominates, and transient tone-channel pressure can be influenced by the player's fingering at attack/release [21]. In Abel's lab set-up, closing one pipe's valve changes the other's pressure and frequency, so they silenced one pipe with an absorber wedge in its mouth to keep air consumption constant [1].
- A slider chest delivers wind to all pipes of a key through one channel; sliders select which speak [20] → **unison pipes of different ranks at the same note share a wind channel and sit close** → strongest acoustic *and* wind coupling for exactly the unison/octave/mutation combinations that make up chorus registrations. **(inferred from [20])**

### 3.6 Practical regimes (in plain terms)

| Regime | Detuning vs. locking width | What you hear |
|---|---|---|
| Locked | inside plateau (≈ ≤1 Hz at ~170 Hz, close spacing) | One pitch, no beating; fundamental reduced (antiphase), octave stronger; stable level |
| Intermittent / hump | at the edge | Slow irregular bursts, phase slips; broadened line; beat period not constant |
| Beating | outside | Classic periodic beating, sinusoidal-ish envelope |

(The numeric width is for the experimental pipes in [1][3]; real organ values vary with scaling, pressure, spacing, level.)

---

## 4. Octaves, mixtures, harmonic locking

- **Fletcher mode-locking** (1978): given modes at ω_i = iω + Δ_i with |Δ_i| < ω, a nonlinear driving force produces a state in which all modes oscillate at exactly integer multiples of a common frequency and constant phase. The mechanism favours near-harmonic modes, large amplitudes and strong nonlinearity [11]. The same logic applies *between pipes* whose partials nearly coincide (octave: partial 2 of the lower pipe ≈ fundamental of the upper; twelfth, fifteenth, tierce etc. in mixtures) **(inferred; the pipe-pair demonstration is the khaen octave result below)**.
- Khaen (free-reed pipes in a wind chest, 251.95 Hz and 503.91 Hz alone): sounded together at low pressure (0.4 kPa) they show 503.5 and 505.9 Hz with audible beats; **at 0.9 kPa the two merge into one frequency** [10]. The paper states multi-note harmonic locking studies are ongoing. Free reeds differ from flue pipes but the phenomenon is the same class.
- Iwata-type iPRC result [9] says the second resonance is the dominant route for entrainment — consistent with octave-pair locking in flue pipes.
- In equal temperament octaves are exact but fifths/twelfths are 1.955 cents off, tierces ~14 cents off; locking therefore depends on temperament **(my arithmetic)**. Sample-set makers already sell "fine tuned mixtures" separately from the recorded originals, implying mixtures normally beat/pull in situ [18].

**Mixtures as chorus:** many pipes at partial frequencies with mixed-in mistuning produce the profuse random beating that blends them into the principal chorus; a sampled mixture that is a single recorded loop lacks the independent slow modulation of each component.

---

## 5. Why sampled organs differ, and what existing VPOs do

### 5.1 The additive-sample problem

With samples, each virtual pipe is a fixed waveform (loop) played back at its own phase; N pipes sum linearly. Differences from real pipes:

1. **Fixed phase relations.** If two ranks use the same recorded loop (or loops with equal period), their relative phase can remain fixed → static comb filtering / partial cancellation or reinforcement. With detuned, independently running real pipes, relative phase evolves and produces beating; in the locked regime it settles to a stable phase relation.
2. **Static detuning is not dynamic coupling.** Hauptwerk draws a random detuning *once per pipe at load* [15]. This creates ordinary beating when notes are not exactly in tune, but does not model neighbour-dependent pitch pulling, locking, or phase slips. Sonus Paradisi criticises static random tuning because the tuning error itself does not evolve and can also create beating between audio channels of the same pipe [17].
3. **No pulling.** Pitch of each pipe is independent of neighbours; no plateau, no hump, no phase slips.
4. **No evolution of beating within a note.** In real organs the beating of coupled pipes "is not constant, but becomes less prominent when the key is held longer (within a span of first second or so)" — Sonus Paradisi's observation that motivated their *Pipe Coupling* slider as a "dynamic chorus effect" [17]. This matches the theory: locking dynamics set in on a time scale of ~1/(plateau width).
5. **Wind interaction is only flow-based.** Hauptwerk's wind model uses fluid dynamics for regulators/wind lines; the resulting per-pipe flow modulates "pitch, amplitude and harmonic content", so "every pipe interacts with every other" through shared wind sag/instability [14][15]. That models the *wind-chest* channel, not the acoustic Mitnahme channel. Per-rank flow randomisation exists (e.g. up to a few % flow; 3.2 % ≈ 3.3 cents) [16].

### 5.2 What Hauptwerk and sample-set producers do

- Random pipe detuning at load; random flow turbulence; random multi-loop selection; tremulant with random per-pipe depth "whilst synchronization remains perfect" [14][15].
- Producers deliberately add mistuning because "mistuning has proved to be one of the most decisive factors in making an organ sound convincing", creating "the desired and expected chorus effect" [18]. The producer's guide describes original-tuning mode as preserving the instrument's measured deviations, often around ±3 cents or more [18]; treat this as producer guidance, not a survey-wide statistical distribution.
- Sonus Paradisi's *Pipe Coupling*: dynamic, user-scaled; slider min = no coupling, "organ best in tune". Designed per sample set; builders note that different chest layouts imply different coupling schemes [17].
- Signal-model synthesis literature (BME) assumed "the coupling between the different pipes is negligible, therefore the different tones can be synthesized independently" [28] — a premise the synchronization literature contradicts for close, similarly-tuned pipes.

### 5.3 What the chorus effect really is (psychoacoustics)

- Dolson (1983, as summarized by Kahlin & Ternström): the prime requirement for perceiving an ensemble is that **each harmonic is amplitude-modulated randomly and independently of other partials, with bandwidth proportional to partial frequency**; frequency modulation alone gives a weaker ensemble impression [22]. With roughly equal loudness, a partial in the ensemble can have almost 100 % amplitude modulation in the lower spectrum; the probability of all partials cancelling at once is very small [22]. Chorus effects driven by a single LFO can produce recognisable cyclic pulsing rather than ensemble-like irregularity [22][32].
- Flutter/wow in voices (≈20 cents or less) yields independent partial amplitude modulation through interference [23].
- Beating perception: below ~15 fluctuations/s is heard as loudness beating, higher as roughness (maximum ~15–75 Hz range then declining; ~75–150 Hz upper limit depending on frequency); beats within a critical band give roughness, beyond it two tones [24]. Partial n of two pipes detuned by δ cents beats at `n·f0·(2^{δ/1200} − 1)` Hz **(my arithmetic)** — so high partials beat much faster than the fundamental, producing the "smearing" that Dolson/KTH describe.
- Collective intonation: many slightly mistuned unison sources are perceived as one in-tune pitch (average-like) with beating texture [29] — i.e. the ear *expects* a cloud.

**Specification derived for our model (my synthesis):** for any two close-pitched sounding pipes, the relative phase should random-walk (outside lock), the beat frequency per partial should scale with partial number automatically (guaranteed if phase is one physical variable and harmonics are slaved), and inside lock the relative phase should be fixed and the fundamental reduced.

---

## 6. What can be simulated in real time

### 6.1 Reduced models, from cheap to expensive

**Level A — Static + stochastic detuning (what VPOs have):** per-pipe fixed offset + random start phase. Fails items 1–4 in §5.1.

**Level B — Phase-only coupling (Adler / Kuramoto-type).** For each sounding pipe *i* maintain a fundamental phase θ_i and update

```
θ_i' = ω_i + ν_i(t) + Σ_{j ∈ N(i)} K_ij · sin(θ_j − θ_i − α_ij)
```

with ω_i from the sample/tuning, ν_i(t) slow noise (wind jitter; ±0.1 Hz-scale seen in [2]), K_ij from pipe distance and relative level, α_ij = propagation phase (ω d/c) plus a constant pipe-pair offset. This is exactly the generalized Kuramoto model `θ̇_i = ω_i + Σ_j K_ij sin(θ_j − θ_i)` of Acebrón et al. [25] with a phase lag. The Kuramoto framework is for large populations of phase oscillators, with a *threshold* coupling beyond which collective lock appears [25]; for the pairwise-local graphs relevant here it reduces to many independent Adler pairs plus chains/clusters. Sawicki's averaged eq. 8 gives the correct pair form `K_ij·sinψ → 2κ sin(α)·sin ψ` for equal amplitudes **(my derivation, §3.4)**; Fischer's model gives κ ∝ 1/d far field and 1/d² near field [3][5].

**Level C — Stuart–Landau (amplitude + phase).** Complex amplitude z_i with `ż_i = (iω_i + a(1 − |z_i|²)) z_i + Σ_j C_ij e^{−iα_ij} z_j`. Adds amplitude changes (Eq. 7 in [5]: `R1' = R1(1 − γR1²/4) − κR2 sin(ψ + τ)`), so lock-in reduces/increases level and the "6 dB" antiphase effect appears *in the oscillator itself* rather than only via audio summation. Cost still O(|E|).

**Level D — full delay-coupled van der Pol ODE per pipe pair (Fischer/Sawicki).** Tractable offline (Ahnert/Abel integrated with odeint [3]); not necessary for playback because the sample already contains the single-pipe waveform.

**Level E — CFD/aeroacoustics.** Research only [4][27].

### 6.2 Applying Level B/C to *sampled* pipes (my design sketch)

1. Each sample/loop stores f0 and a reference (source) phase; harmonics are recorded and therefore already slaved to the fundamental.
2. Playback rate r_i(t) = r_i,0 · (1 + δ_i(t)); δ_i from the coupling term / (2π f0). Pitch pulling is then automatic (Δν = 0 in the plateau), the saddle-node square-root approach emerges, and the hump regime emerges from added noise on ν_i (Abel's three explanations for the hump are exactly noise/critical-fluctuation candidates [1]).
3. Phase relation inside lock: implement the stable φ as a small **time shift of the playhead** (Δt = φ/(2πf0)). A time shift changes harmonic n's phase by nφ — reproducing the measured fundamental-in-antiphase / second-harmonic-in-phase structure without modelling harmonics separately [1].
4. Sum in the *far-field* (listener) domain: because the two pipes are separate sources with separate positions, interference follows from the mixing/spatialisation stage. In the lock the fundamental then drops (Abel: `A ∝ 1 + cos φ0` for the centerline) — physically plausible but dependent on the microphone position convention used in the sample set (see open questions).
5. Update rate: Adler dynamics are on the Hz scale (plateau widths ~1 Hz, lock-in ~ hundreds of ms to seconds); integrating at block rate (e.g. 64–512 samples at 48 kHz = 94–750 Hz) is more than adequate **(my estimate)**. Use phase-wrapped differences and an unconditionally stable discretisation (phase steps ≪ 1 rad per update).
6. **Graph sparsity** (**my estimate, not from a source**): couple only pipes in the same division/chest with (a) same or adjacent note channel, (b) |f_i − f_j·p/q| within a lock bound for small p/q (1:1, 2:1; optionally 3:2, 3:1), (c) separation below a cutoff where κ falls beneath noise. With ~2 000 simultaneously sounding pipes and ~8 neighbours each, that is ~16 000 `sin` evaluations per update — trivial (≪1 % of one core at ~700 Hz) compared with convolution reverb and per-sample resampling.
7. Strength calibration: scale K_ij so that plateau width and distance dependence match published tongues [1][3][4]; use the κ(τ)=κ1/τ²+κ2/τ form for the 5 cm–1 m range [5]. Provide per-rank "coupling" (scale of pipe mouth opening / level) because louder pipes couple more (Arnold-tongue linearity with drive amplitude over 3 decades [2]).
8. **Do not synchronise what a real organ doesn't**: widely separated divisions/rooms, different windchests far apart (builders deliberately separate semitone neighbours [13]), and pipes whose frequency ratio is far from a low-integer ratio.

### 6.3 Wind coupling (separate, shared channel)

- A shared-pressure bus per windchest/reservoir; each sounding pipe withdraws flow ∝ f(level, pipe scale); pressure follows a first/second-order wind-line model; per-pipe pitch/level/harmonic modulation as in Hauptwerk (flow → pitch ~1:1 in percent-semitone terms for diapasons [16]). Pressure waves along trunks are important for realism [21] but expensive at full fidelity; Hauptwerk exposes a quality/CPU trade-off for exactly this [14].
- Because *pressure* couples all pipes, but *acoustic* coupling is local, the two must be separate model layers (Mitnahme requires proximity; wind coupling scales with demand on the same chest).
- Tremulants act on this layer and "synchronization remains perfect" in current VPOs [15], whereas in real organs the tremulant interacts with locking (open question).

### 6.4 Control of "perfect tuning vs. life"

Sonus Paradisi's tuning guide shows the knobs users want: temperament, random pitch error, flow randomisation, wind model depth, coupling and detuning sliders, fine-tuned mixtures [18]. Our model should expose **one** physical "pipe interaction amount" instead of unrelated knobs — scaling κ and noise — and a separate "static tuning spread".

---

## 7. Implications for Schwellwerk

1. **Treat phase as a first-class per-pipe state.** Every sounding pipe carries a source phase θ_i and instantaneous pitch ratio; do not let samples free-run on fixed loops with fixed relative phases. Random initial phase at note-on is mandatory (avoid cross-pipe correlation, comb filters) — cheap and a first win over naive samplers.
2. **Implement a sparse Adler/Kuramoto layer (Level B) in v1, Stuart–Landau (Level C) in v2.** It gives: pitch pulling, lock plateau, intermittent regime, beating that decays toward lock during the first second (the one observable already commercially valued [17]), antiphase fundamental reduction and octave emphasis.
3. **Geometry matters: the data model needs pipe positions** (x, y, z on chest, rank row, façade vs. interior), a chest/channel id, and per-rank source level. Coupling constants κ ∝ 1/d far-field, 1/d² near [3][5]; propagation delay phase ωd/c gives the lock-state selection (in/antiphase, sign of coupling) [5]. This also feeds the spatial rendering of Schwellwerk, so the same geometry is reusable.
4. **Distinguish three layers** and expose them separately: (i) static tuning spread (voicer/temperament), (ii) wind-chest coupling (shared pressure, slow, amplitude/pitch; demand-driven), (iii) acoustic mutual locking (local, fast, phase). Existing VPOs have (i) and (ii); (iii) is the missing piece [14][17][18].
5. **Octave/mutation coupling** (1:2, 2:3, 1:3) should be included with strongly reduced strengths: second-resonance entrainment [9] and khaen octave locking [10] say it is real, but locking range for non-unisons is narrower **(inferred)**.
6. **Chorus/ensemble realism check:** validate with the Dolson criterion — measured per-partial amplitude modulation spectra of (e.g.) principal 8'+4' chorus recorded from the model must show independent random AM with bandwidth ∝ partial number [22]. This is a quantifiable test for "sounds like real, not like Hauptwerk".
7. **Make the sampling workflow pipe-interaction aware:** record rank samples as single pipes (as today) but also capture, for a subset, pairs/triples at known spacings and detunings (unison, octave, chromatic neighbours, same channel) to *fit* K, α and noise (the Abel/Ahnert reconstruction approach [2] shows how to fit a van der Pol-like oscillator and coupling from recorded data; Kralemann et al. phase-dynamics reconstruction is cited there [2]).
8. **Per-pipe control rate, vectorisable:** store θ, ω, noise state in SoA arrays; update coupling in the control thread per audio block with SIMD; apply δr as a ramp. No lock contention with the audio thread beyond one atomic swap of the per-pipe rate array.
9. **Keep the user-facing "off" switch** — the community explicitly wants "perfectly in tune" modes [18]: provide zero-interaction, equal-temperament, locked-unison-off presets, but default to physical.
10. **Do not over-sync.** A model that locks everything produces dead, thin, cancelled sound (the antiphase fundamental drop). Real builders avoid it with spacing; our default K must be tuned so that *only closely spaced, closely tuned pairs* lock, and célestes (designed 2–3 Hz beating, e.g. 440/442 Hz [20]) must beat when intended — but a céleste pair on the *same chest, closely spaced* would lock in reality if too narrow, which is a deliberate historic tuning constraint **(inferred from [1][8][13][20])**.

---

## 8. Open questions

1. **Source phase vs. microphone phase for sampled pipes.** The theory couples the *air-sheet* phase of each pipe; recordings give pressure at a microphone with unknown phase offset (distance, room, mic placement). How to define a reference source phase per sample (e.g. from inside-the-resonator probe, or by fitting) so that α_ij is physically meaningful? Fischer treats the microphone signal as the oscillator state "with a phase shift accounting for distance" [2][3], which is not enough for arbitrary mic positions.
2. **Amplitude of the coupling in real organs** (not lab miniature organs): there is little published data on K vs. distance for full-scale pipes with real voicing, languid/mouth geometry, nicking and pressures. Is the 1–10 mm distances regime relevant at all in real chests (pipes typically tens of cm apart)? Sawicki notes the model fails below 5 cm [5]; the intermediate field is the interesting one.
3. **Reed pipes**: reed–resonator coupling strength varies from strong (trumpets) to weak (vox humana) [31]; no quantitative reed-pipe pair locking data found in this search.
4. **Transient entrainment**: how does an already-sounding neighbour modify the attack (speech) of a newly starting pipe? Fletcher's transient theory exists but Mitnahme during the transient is not covered in the sources found [11].
5. **Tremulant × locking**: tremulant modulates wind of all pipes coherently (breaks lock? widens plateau?) — unsurveyed here. Hauptwerk keeps tremulant sync "perfect" [15].
6. **Passive resonance of silent neighbours** (the PRL's Helmholtz-like absorption [2]) — does it matter at the level of an organ section, and does it explain level differences between single-pipe recordings and full-organ playing?
7. **Multi-pipe (≥3) locking and clusters:** pair theory is solid; clusters on a channel (e.g. Mixture, Cornet) behave Kuramoto-like but experiments were pair-only [25][1]. Is partial synchronisation (clusters of 3–6) audible/important?
8. **Level of physical fidelity vs. perceptual returns:** is Level B enough, or does amplitude/Level C matter audibly? Needs listening tests (A/B against real organ recordings with known pipe pairs).
9. **Modelling hump/intermittent regime:** noise model (colored wind jitter; ±0.1 Hz at seconds scale in the lab [2]) vs. critical fluctuations — need measured spectra from real organs.
10. **Perceptual calibration of "mistuning spread":** published guidance (typical real-organ deviations ±3 cents or more [18]) is anecdotal; measure from real-organ recordings.
11. **Temperament and mixture design** interact with locking (fifth/tierce partials near-coincident); how should the fitted data be stored per sample set?

---

## 9. Sources

Only links that were actually seen (opened or returned by search) in this research session.

1. M. Abel, S. Bergweiler, R. Gerhard-Multhaupt, *Synchronization of organ pipes: experimental observations and modeling*, J. Acoust. Soc. Am. 119(4):2467–2475 (2006), doi:10.1121/1.2170441 — https://arxiv.org/abs/physics/0506094 (full text: https://arxiv.org/html/physics/0506094v2 ; PubMed https://pubmed.ncbi.nlm.nih.gov/16642859)
2. M. Abel, K. Ahnert, S. Bergweiler, *Synchronization of Sound Sources*, Phys. Rev. Lett. 103, 114301 (2009), doi:10.1103/PhysRevLett.103.114301 — https://arxiv.org/abs/0904.2449 (HTML https://arxiv.org/html/0904.2449v2)
3. J. Fischer, S. Bergweiler, M. Abel, *The Arnold-Tongue of Coupled Acoustic Oscillators*, arXiv:1311.5797 (2013) — https://arxiv.org/abs/1311.5797 (HTML https://arxiv.org/html/1311.5797v1)
4. J. L. Fischer, R. Bader, M. Abel, *Aeroacoustical coupling and synchronization of organ pipes*, J. Acoust. Soc. Am. 140(4):2344 (2016), doi:10.1121/1.4964135 — https://pubmed.ncbi.nlm.nih.gov/27794343
5. J. Sawicki, *Importance of near- and far-field coupling for the synchronization of organ pipes*, arXiv:2504.00556 (2025) — https://arxiv.org/abs/2504.00556 (HTML https://arxiv.org/html/2504.00556v1)
6. J. Sawicki, *Synchronisation zweier Labialpfeifen*, arXiv:2504.02896 (2025) — https://arxiv.org/abs/2504.02896
7. J. Sawicki, M. Abel, E. Schöll, *Synchronization of organ pipes*, Eur. Phys. J. B (2018), arXiv:1708.06571 — https://arxiv.org/pdf/1708.06571
8. S. Bergweiler, M. Abel, D. Zscherpel, *Synchronisation von Orgelpfeifen durch externe Schalldrucksignale* (DAGA) — https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/003206.pdf
9. *Acoustic measurements of the infinitesimal phase response curve from a sounding organ pipe*, ScienceDirect (2019) — https://www.sciencedirect.com/science/article/pii/S0375960119301811
10. *The Khaen as a Miniature Pipe Organ*, ISMA 2019 — https://pub.dega-akustik.de/ISMA2019/data/articles/000069.pdf
11. N. H. Fletcher, *Mode locking in nonlinearly excited inharmonic musical oscillators*, J. Acoust. Soc. Am. 64:1566–1569 (1978), doi:10.1121/1.382139 — https://newt.phys.unsw.edu.au/music/people/publications/Fletcher1978.pdf (record: https://openresearch-repository.anu.edu.au/items/1d8bad29-2dc7-497f-aa82-fba565d85f9d)
12. N. H. Fletcher, *The nonlinear physics of musical instruments*, Rep. Prog. Phys. 62:723–764 (1999) — https://www.phys.unsw.edu.au/music/people/publications/Fletcher1999a.pdf
13. *Aspects of Sound Structure in Historic Organs of Europe*, Springer (2024) — https://link.springer.com/chapter/10.1007/978-3-031-57892-2_13
14. Hauptwerk Installation and User Guide (v8.0), Milan Digital Audio (2023) — https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkInstallationAndUserGuide.pdf
15. Hauptwerk 6 Features Data Book — https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf
16. Hauptwerk Custom Organ Design Module User Guide — https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2018/07/HauptwerkCustomOrganDesignModuleUserGuide.pdf
17. Sonus Paradisi, *Pipe Coupling Phenomenon* — http://www.sonusparadisi.cz/en/blog/pipe-coupling-phenomenon
18. Sonus Paradisi, *How to Make a Hauptwerk Sample Set Sound Perfectly in Tune* — https://www.sonusparadisi.cz/en/blog/how-to-make-a-hauptwerk-sample-set-sound-perfectly-in-tune
19. Craftsman Pipe Organs, *Is Living Wind a Defect?* — https://www.craftsmanpipeorgans.com/historic-organ-design/historical-wind-raising/living-wind
20. Pipe Organ Map: *Tremulants and Moving Wind* https://pipeorganmap.com/learn/organ-mechanics/tremulants ; *How Different Windchests Select Pipes* https://pipeorganmap.com/learn/organ-mechanics/windchest-types ; *Follow the Wind* https://pipeorganmap.com/learn/organ-mechanics/wind-system
21. T. Carlsson, *On Dynamic Behaviour of Wind Systems for Pipe Organs*, Chalmers doctoral thesis (2002) — https://research.chalmers.se/en/publication/579
22. D. Kahlin, S. Ternström, *The Chorus Effect Revisited – Experiments in Frequency-Domain Analysis and Simulation of Ensemble Sounds* (1999) — https://scispace.com/pdf/the-chorus-effect-revisited-experiments-in-frequency-domain-2qjmkeqbfo.pdf
23. S. Ternström, *Choir acoustics – an overview of scientific research published to date* (KTH QPSR) — https://www.speech.kth.se/qpsr/2002/2002_43_1_001-008.pdf
24. P. Vassilakis, R. Kendall, *Psychoacoustic and cognitive aspects of auditory roughness* (2010) — https://acousticslab.org/papers/VassilakisKendall2010.pdf
25. J. A. Acebrón, L. L. Bonilla, C. J. Pérez Vicente, F. Ritort, R. Spigler, *The Kuramoto model: A simple paradigm for synchronization phenomena*, Rev. Mod. Phys. 77:137 (2005), doi:10.1103/RevModPhys.77.137 — https://link.aps.org/doi/10.1103/RevModPhys.77.137 (preprint https://scala.uc3m.es/Papers/2005/acebron_bonilla_perez_RMP_2005.pdf)
26. J. Angster, P. Rucz, A. Miklós, *Acoustics of Organ Pipes and Future Trends in the Research*, Acoustics Today 13(1) (2017) — https://acousticstoday.org/wp-content/uploads/2017/01/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf
27. J. L. Fischer, R. Bader, M. Abel, *Navier-Stokes meets Synchronization* (talk slides, NOFUN 2016) — https://www.foamacademy.com/wp-content/uploads/2016/05/Talk_JLF_Navier-Stokes_Synchro.pdf
28. B. Bank et al., *Signal- and Physics-Based Sound Synthesis of Musical Instruments* (BME) — https://home.mit.bme.hu/~bank/publist/perpol03.pdf
29. L. Lacasa, *Emergence of collective intonation in the musical performance of crowds*, arXiv:1608.01943 — https://arxiv.org/html/1608.01943v2
30. J. L. Fischer's publication list (Hamburg; includes thesis *Nichtlineare Kopplungsmechanismen akustischer Oszillatoren am Beispiel der Synchronisation von Orgelpfeifen*, Potsdam 2014, https://publishup.uni-potsdam.de/frontdoor/index/index/docId/6958 ; JASA abstracts 2013/2014/2018) — https://www.kulturwissenschaften.uni-hamburg.de/en/sm/personen/fischer/publikationen.html
31. Fraunhofer IBP, *25 Years Applied Pipe Organ Research*, ISMA 2019 (reed pipe coupling strengths) — https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf
32. Sound On Sound, *Where To Use Processors & Why: Part 4* (chorus emulation limits) — http://www.soundonsound.com/techniques/where-use-processors-why-part-4

Not read (only seen as references, so not relied on): Angster, Angster & Miklós, AES Preprint 3534 (1993); Stanzial, Bonsi & Gonzales, ISMA 2001; Pikovsky, Rosenblum & Kurths, *Synchronization* (2001); Kralemann et al. PRE 77, 066205 (2008).
