# 03 – Reed (lingual) pipe physics and what it means for Schwellwerk

Research note for the Schwellwerk VPO project. Scope: beating vs free reeds, shallots, tongues, tuning wire, resonators, tongue–resonator coupling, attack, pressure/temperature sensitivity, spectra of the main reed stops, and nonlinear/physical models.

Confidence labelling: **[solid]** = peer-reviewed or thesis-level measurement; **[workshop]** = organ-builder lore, plausible but not measured; **[unsure]** = my inference or something I could not verify. I could not open the full text of several JASA/Acustica papers (abstracts only). Where I rely on an abstract I say so.

---

## 1. Summary

1. **A reed pipe is two oscillators in series, not one.** A lightly damped metal tongue (Q ≈ 100) sets the pitch. An air column above it shapes the spectrum and pulls the pitch, by an amount that depends on coupling strength. Flue pipes are the opposite: the air column dominates and the jet follows it [1][2][5].
2. **Coupling strength varies enormously across stops.** Trumpets/Posaunes (full-length conical resonators) are strongly coupled. Vox humana, Krummhorn and Clarinet (short cylindrical resonators) are weakly coupled [2][9]. Many "rules" (temperature drift, pressure sensitivity, attack, regulation) follow from this one parameter.
3. **The tongue/resonator interaction is nonlinear and has regime changes.** Shortening the tongue with the wire does not move the pitch smoothly. Near each resonator eigenfrequency the pitch **jumps from just below to just above** the resonance, with "forbidden" bands in between [3]. A tongue tuned slightly above the resonator breaks to a higher mode ("flies off its note") [7][10].
4. **Beating-reed output is a pulse train.** The tongue closes against the shallot once per period, so the shallot sees a sharp pressure pulse with a very rich spectrum. Trombone C2 (65 Hz) shows ≥75 harmonics out to ≥5 kHz [8]. A naked reed shows ~40 harmonics, and the resonator cuts this to ~17 [9]. The shallot also rings at about 1.7 kHz (F3 Trompette, 175 Hz) each time the reed closes, adding a formant [3][11].
5. **Reeds speak fast but not instantly.** They start "explosively and slightly late". The attack is a few to ~10 cycles of a pre-speech tone at the tongue's own frequency, then a jump to full speech [12]. Attack time scales with period, so bass reeds are slow [12]. Free reeds (Clarinette, Cor anglais) have staggered partial onsets and a characteristic "step" in the attack, with no chiff [13].
6. **Temperature behaviour is the big VPO-relevant difference.** Flues follow the speed of sound (≈ +3 cents/°C, ≈ +31 cents per 10 °C). Reeds drift less, or even the opposite way, depending on coupling. Full-length trumpets roughly follow flues but lag. Short-resonator reeds barely move [14][15]. After warming up, the reeds sound flat against the flues. Sampled organs freeze this relationship, and a physical model can make it live.
7. **Pressure sensitivity differs per pipe type.** Flue pipes show ~30–120 cents per unit relative pressure change, depending on scale. The cylindrical Reed pipe in Liljencrants' data behaved irregularly [16]. For lingual pipes the amplitude of the fundamental follows pressure but the pitch response is small and non-monotone, apart from a large pitch rise at high pressure caused by beating against the lay [17][18].
8. **Published physical models exist and are tractable.** Rucz et al. use a modal Euler–Bernoulli tongue, a Bernoulli flow model with a "useful section" (cross-section as a function of displacement) and a contact spring, and a reflection-function convolution for the resonator. They run time-domain simulations at ~192 kHz with a fixed-point iteration per step [4][6]. This is not real-time-cheap but is a plausible offline analysis tool, and a simplified version could be real-time.

---

## 2. Detailed findings

### 2.1 Beating vs free reeds, and shallot types

- **Beating (striking) reed** (aufschlagende Zunge): the tongue closes against the shallot face once per period and never enters the opening. Used in Trumpet, Posaune, Krummhorn, Vox humana. **Free reed** (durchschlagende Zunge): the tongue swings through a slot in the shallot plate without contact, as in harmonium/accordion. Used in the German 19th-century Clarinette, Cor anglais, Physharmonika-type stops [4][13].
- Terminology in the literature is not consistent. Some organ-builder sources assign Oboe to free reeds, but Braasch & Ahrens treat their Klarinette and Cor anglais as free-reed stops [13] and Rucz's thesis lists Clarinet and Oboe stops as free reeds [4]. **[unsure]** which Oboes in practice are free vs beating. Most English/French Oboes are beating reeds.
- **Free reeds** have a nearly **sinusoidal-ish tongue motion with no hard closure**, so the spectrum is steeper (Braasch: near-linear decline in dB with frequency). They show **weak even partials** at low frequency, as in the orchestral clarinet [13]. Measured F♯4 spectra show a formant near 9–11 kHz in the Clarinette/Klarinette [13]. The attack is slower than a striking reed's (see 2.7).
- **Shallot types** (workshop sources, supported by Rucz/Angster measurements):
  - **Open (French) shallot**: opening cut as wide as possible along the whole face. Gives "more sound, more fundamental" in Cook's phrasing, but Pykett says open shallots "generate the most extensive harmonic series" and can sound coarse [19][20]. These two statements conflict in wording. The reconciling idea is that a *wide* aperture gives high flow and a large pressure swing at the shallot, and a *full length* aperture gives a progressive closing. **[unsure]** which dominates the spectrum.
  - **Closed (German/English-type) shallot**: opening narrower at the wedge end. Emphasises upper partials per Cook [19], while Pykett says closed/truncated apertures suppress extreme harmonics for smoother tone (Horn is the "ultimate example") [20]. Again conflicting phrasing; the underlying consistent claim is that **aperture geometry plus tongue curve controls the harmonic content of the shallot pulse**.
  - Fletcher's explanation (quoted by Craftsman): *full closure + short opening* gives pulses that begin and end sharply (many high harmonics, bright); *incomplete closure + long opening* gives gentler pulses with fewer high harmonics [21].
- Facing: a leather-covered shallot face gives a darker tone, a bare brass face is brighter [19].
- Angster, Dolde, Peter & Miklós (JASA 135, 2014) measured the effect of shallot termination angle on Trompete reflection properties. I only saw the abstract [22]. **[unsure]** details.

### 2.2 Tongue: curvature, thickness, weight, tuning wire

- The tongue is a **clamped Euler–Bernoulli cantilever**. Rucz's models write one modal ODE per mode: q̈ₙ = −2βₙωₙq̇ₙ − ωₙ²qₙ − fₙ/(ρbh) [4][6]. Rucz measured a brass tongue with **f₁ = 98.5 Hz, Q₁ = 108** [6], so the tongue has little internal damping. Brass: E ≈ 105 GPa, ρ ≈ 8860 kg/m³ [6].
- **Plucked vs blown frequency differ.** Miklós et al. 2003: a blown reed vibrates at a *higher* frequency than a plucked one, and a large-amplitude plucked reed shifts upward because the effective vibrating length changes within each cycle. The effective vibrating length at small amplitude is ~3 mm shorter than the apparent free length (contact at the wire). They also observed **subharmonics** (peaks half-way between harmonics) explained by parametric instability, where the sound field modulates the stress in the tongue [23]. So **the tongue is a nonlinear oscillator: its pitch depends on amplitude**, and the sounding frequency lies just below the pressure-loaded resonance (Craftsman, citing Fletcher-style reasoning) [24].
- **Curvature (workshop rules, Hinton/Bonavia-Hunt/Barnes/Monette via Craftsman)** [21]:
  - Too flat: the tongue seals the shallot, the pipe is silent or speaks weakly with a transient *slap* (Cook also describes a slap transient when curvature is too small [19]).
  - Smooth curve: contact point rolls progressively along the shallot toward the tip, giving a rounder tone. A flat spot produces abrupt contact and a harsh tone.
  - Within the working range, **more curve = slower start and more power; less curve = faster start and weaker tone**. Too much curve gives wind rushing through with no note.
  - Thicker tongue on lower wind needs less curve.
  - Plitnik & Angster found that both shallot and curvature have a remarkable effect on tone but found no simple relation between curvature and speech/stationary sound [4]. Vibrometer-based studies of curvature also exist (JASA 2000, "Vibration characteristics of pipe organ reed tongues and the effect of the shallot, resonator, and reed curvature") but I could only see its abstract [25].
- **Thickness and weight**: thicker tongues are louder and darker with a stronger fundamental [19]. Brass weights on the free tip allow a shorter tongue at a given pitch and give "more fundamental". Excess weight or curve delays the attack [12][19].
- **Tuning wire**: sets the free length. Shortening raises pitch. Rucz's thesis notes that because of curvature and friction the effective free length can be a few mm shorter than geometric [4]. Practical corollaries: the wire is a nonlinear tuning handle (jumps near resonances), the wire can move (tuning wanders even at constant temperature), and a "curve within a curve" has been observed in tongues after repeated wire movement [24][26].

### 2.3 Flow and excitation (Hirschberg, Bernoulli, hysteresis)

- Quasi-stationary flow through a reed channel (Hirschberg, van de Laar et al. 1990): separated flow with a contraction (vena contracta) factor α ≈ 0.5 when the channel is short (L/h < ~4); reattachment and α ≈ 1 for long channels (L/h > 4) at high Reynolds numbers. The flow is Bernoulli-like: U = α·S(t)·√(2Δp/ρ) [27][28].
- **Hysteresis** in the separation/reattachment transition produces a Bernoulli force that differs on opening and closing, and may explain self-oscillation without acoustic feedback (as seen in the bare reed). Measurements on a valve (organ reed analogue) showed hysteresis even at low Strouhal numbers (Sr ~ 0.01), i.e. the flow is *not* purely quasi-stationary [27][28].
- For organ pipes, Rucz et al. use **α_vc = 0.6** and a Millot–Baumann "useful section" S_u(u) built from side, triangular and front areas as a function of tip displacement [6]. The 2014 beating-reed model takes a laminar gap flow for the Bernoulli force on the tongue, a contraction region with unsteady (inertance) term, an expansion region with momentum balance, and a stiff contact spring *f_rest = −y·E·w/h* when y < 0 [29].
- Hirschberg's group conclusion: **the strong increase of frequency with blowing pressure at high pressure is mainly due to the reed beating against the lay**, not the flow nonlinearity [27][28].
- Miklós et al. 2003 also showed that a reed without a resonator can self-excite purely **aerodynamically**, i.e. no acoustic feedback is necessary [23].

### 2.4 Resonator shape and length

- **Conical** (Trumpet, Posaune, Oboe, Tuba): all harmonic modes present, acts as impedance-matching horn (louder). Full-length ≈ same length as an open flue of the same pitch. Resonator "scale" (flare): wider cone favours fundamental and low partials, narrower cone favours upper partials, because narrower tubes bring more of the (inharmonic, stretched by end correction) tube resonances close to the exact harmonics of the reed [19][20].
- **Cylindrical, half-length** (Clarinet, Krummhorn, Dulzian, "regals"): behaves like an inverted stopped pipe, favouring odd partials and suppressing evens. The only requirement is constant cross-section, not circularity [20]. Quiet, because there is no horn matching at the open end [20].
- **Fractional length**: ¼, ½, ¾ for Clarinets, Krummhorns, Vox humanas, and bass octaves of many conical stops. Overtones rather than the fundamental are encouraged. Pitch is set by the tongue, so a short resonator can sound at a lower pitch than a longer one (Krummhorn b with half-length vs c' with full-length) [19].
- **Half-length conical pedal reeds**: a half-length cone has **no resonance at the fundamental**, so the fundamental is weaker. Nonetheless, Pykett argues the ear reinserts it when many harmonics exist (his experiment: trombone C2 = 65 Hz with ≥75 harmonics, the fundamental is 20 dB below the 2nd harmonic and can be removed with no timbre change; it is audible when the 2nd harmonic is removed) [20]. **[workshop-level evidence, audio listening by one author]**.
- **Harmonic (over-long) resonators**: upper two octaves of Trumpets are often double-length for stronger fundamentals [19].
- **Voicing curl / slot / cap**: openings in the resonator wall and capped slotted tops serve as tuning and tone devices [19].
- **Modeling**: Rucz's thesis extends 1-D transmission-line models to conical and composite waveguides, with a finite-element-derived radiation impedance for flared ends and a low-frequency shallot length correction **ΔL_sha = C·r_sha·√(S_sha/S_open)** [4]. Here C is fitted (about 2.2 for the tested shallots), r_sha is the shallot's inner radius, and S_sha/S_open is the ratio of shallot area to the free opening area. Validation: Crumhorn (2′ C, 262 Hz) mode errors < 12 cents without shallot, up to 65 cents at the 4th mode with shallot (the shallot model is a low-frequency approximation). The Vox humana resonator's first mode error went from 120 cents (Levine–Schwinger) to 26 cents with FEM radiation impedance [4]. The tool ReedResonatorSim (Rucz 2013) synthesises steady-state spectra by filtering a measured or artificial excitation with the transfer function p_out = H(ω)·U_in(ω) and applying an ADSR, explicitly *not* modelling the attack [4].

### 2.5 Tongue–resonator coupling

- **Frequency pulling and forbidden bands** (Miklós, Angster, Pitsch & Rossing 2006): with the resonator attached, the sounding frequency jumps abruptly from below to above each resonator eigenfrequency as the reed is shortened, with forbidden domains near resonances. Without the resonator the frequency is continuous [3].
- **Time-domain model of a blown-open dynamic tongue** (Rucz, Angster, Miklós 2022): brass tongue 40×4.5×0.3 mm, resonator 555 mm long (f_r1 = 150 Hz). Sweeping the tongue frequency relative to the resonator showed: **no sound near f_t/f_r = ½ and 2**; the biggest amplitude when the tongue is tuned slightly above the resonator, but then the fundamental is weak and the sounding pitch depends on blowing pressure; **tuning the tongue 1–2 semitones below the resonator gives moderate amplitude, strong fundamental and pitch independent of pressure** (the practical sweet spot). The sounding frequency departs from the tongue frequency and moves toward the resonator frequency [6]. This is for a *blown-open* free tongue without shallot, so extrapolation to beating reeds is **[unsure]**, but the qualitative picture (stability below a resonance, break above it) matches organ-builder accounts [10][24].
- **Coupling strength is the knob**: "Trumpet pipes are characterised by strong interaction between resonator and reed, whereas in stops such as the Vox humana the coupling is weak" [2]. Workshop language: tongue too sharp for the resonator → "close", throttled; too flat → "free", coarse (Barnes via Craftsman) [24]. Large tuning-wire changes can disturb regulation, and a tongue that is tuned too sharp breaks to a higher mode (Skinner) [14][24].
- Pre-speech: the pipe may first sound at the tongue's own frequency before jumping to the full-speech frequency after ~10 cycles (Woolley & Campbell, clarinet pipe, via Craftsman) [12]. Threshold-speech and full-speech frequencies differ and the pressures to reach each differ (hysteresis again).
- **High-Q shallot ringing**: when the reed closes it excites an acoustic oscillation in the shallot at about **1700 Hz in an F3 Trompette (175 Hz)**, rising in frequency as the reed closes and damped by the resonator. It "strengthens a certain range of harmonics" and acts as a formant [3][11]. Without a resonator the waveform is a periodic train of decaying high-frequency oscillation [3].

### 2.6 Spectra of the main reed stops (measured numbers)

| Stop / pipe | Measurement | Source |
|---|---|---|
| Trombone 16′ C2 (65 Hz), Hill Norman & Beard 1962 | ≥75 harmonics out to ≥5 kHz; fundamental ≈36 dB vs 2nd harmonic ≈56 dB | [20] |
| Trumpet 8′ F♯3 (≈370 Hz), Rushworth & Dreaper 1927 | ~11 harmonics visible within 5 kHz | [20] |
| Cornopean, middle C | naked reed: ~40 harmonics; with resonator: ~17 harmonics | [9] |
| Swell Oboe 8′ (Walker 1858) F♯3 | ~9 harmonics within 3 kHz (quiet, few partials) | [20] |
| Orchestral Oboe 8′ (Wurlitzer 1933) F♯3 | ~18 harmonics within 7 kHz | [20] |
| Krummhorn 8′ C3 (HNB 1962) | even harmonics suppressed (cylindrical); thinner and more plaintive than Clarinet | [20] |
| Krummhorn 8′ F♯4 (Klais, striking reed) | slower amplitude decline than free reeds; harmonics decline more slowly than free reed pipes but faster than Principal? (Braasch: free reeds have a *stronger* decline than Krummhorn, softer than Principal) | [13] |
| Free-reed Clarinette 8′ F♯4 (Walcker 1900, Klais 1998) | nearly linear dB decline with frequency; odd partials ≫ even; formant at ~9 kHz / ~11 kHz | [13] |
| Vox humana 8′ (Wurlitzer 1933) | dominant harmonic at ~1850 Hz regardless of note (20th harmonic at bottom C, 5th at F♯3); formant moves only ×2.4 over 4 octaves vs ×16 for pitch | [20] |
| Vox humana (Gabler, Weingarten 1750) | formant 1.8 kHz (tenor C♯) → 4.4 kHz (top A), ×2.4 vs ×6.4 pitch; formant at 13th harmonic in the bass to 5th at top; Q high enough for enhancements of tens of dB | [30] |
| Vox humana resonator (Rucz, tuned to 3rd harmonic 588 Hz for a 196 Hz pipe) | designed so first acoustic mode amplifies the 3rd harmonic; the ReedResonatorSim example had the first mode between partials 3 and 4, a suboptimal design | [4] |

Two principles apply:
1. **Organ reeds have "travelling" formants.** A normal reed stop's resonator is tuned relative to the pipe, so formants track pitch (Bode's term). The Vox humana is a deliberate exception with a nearly *static* formant, like the singer's formant [30].
2. The reed's own pulse spectrum, set by wind pressure, shallot aperture and curvature, is almost independent of the resonator and the resonator then filters it [20]. Pykett (note 6 in [30]) argues shallot resonance itself doesn't matter at a listener's ear; Rossing/Angster's 1.7 kHz shallot ringing [3][11] and Rucz's evidence that shallot geometry matters in the 4–6 kHz mode range [4] suggest it can matter at least for upper-partial colour. **[unsure]** which is right in practice.

### 2.7 Attack behaviour

- **Braasch & Ahrens (Acustica 86, 2000)**: attack transients of three free-reed stops (Klais Klarinette 8′, Walcker Clarinette 8′ and Cor anglais 8′), a striking reed (Krummhorn 8′) and flue (Principal 8′) were measured across the compass, using per-partial Hilbert envelopes and a −50 dB → −5 dB onset-time definition [13]:
  - Free reeds: **gradually longer initial delay for higher partials**, plus a **step in the attack curve** in every partial except the fundamental (a double peak in the derivative; the peaks are further apart at higher pitch and merge in the bass). No chiff.
  - Striking reed (Krummhorn): partials start almost simultaneously, shortest attack time across the compass (except C5).
  - Peak rate of log-amplitude change, averaged over the first six partials: Krummhorn ≈ 3500 dB/s, Klarinette ≈ 2700 dB/s, Principal's third partial ≈ 6500 dB/s (the chiff). Typical single-partial peaks 1100–4200 dB/s, at 19–55 ms after onset [13].
  - Free-reed rise time is shorter than the striking reed's only above C4 vs the Principal; in the bass the Principal is slower, in the treble the free reed is slower [13]. The perceived "sluggishness" of free reeds comes from the *delay of upper partials and the missing chiff*, not rise time [13].
  - The orchestral clarinet played with a hard tongue attack behaves like a striking reed, with a soft attack like a free reed. Backus: the clarinet reed only touches the mouthpiece when played loudly. So **beating vs free is dynamics-dependent in single reeds** [13].
- **Reed onset (Woolley & Campbell, via Craftsman)**: a clarinet pipe starts at the tongue's own frequency for ~10 cycles, then jumps to full speech. Different pipes in a stop need approximately the same number of cycles to settle, so **settling time ∝ period** [12]. Charles Fisk: trumpet-type reeds begin "explosively and often slightly late", with the lateness depending on tongue curvature [12]. Low reeds use weights, pneumatic starters (32′), or half-length resonators to speak faster [12].
- Rucz's 2014 simulation: after the key opens, the tongue moves to a new equilibrium under rising boot pressure, small oscillations grow, and the amplitude stabilises when the tongue first hits the shallot at **t ≈ 180 ms** in that (unvalidated, qualitative) simulation. In steady state the pressure shows the reed period superimposed with the shallot/resonator's first acoustic mode [29]. **[unsure]** whether 180 ms is realistic; that simulation had not been compared quantitatively to measurements.
- Expected transient *sound* features of a real beating reed (inference from the physics above, **[unsure]**): initial wind-hit noise, tongue slap if curvature is low, a short pre-speech tone at tongue frequency, a pitch glide/jump to the coupled frequency, and a growth of the amplitude ~exponential with per-partial delays.

### 2.8 Pressure sensitivity and the effect of wind

- **Rucz/Angster/Miklós 2022 (blown-open pipe)**: threshold pressure ≈120 Pa measured (100 Pa simulated); pressure rise time constant of 45 ms was used; pitch stable ±2 cents over 20–640 Pa measured. That is a special construction designed to be pressure-insensitive [6]. It supports the notion that **ordinary beating-reed pipes are strongly pressure-sensitive in both pitch and timbre**, a statement made explicitly in the introduction of the same paper: "both flue and beating reed pipe ranks are sensitive to the blowing pressure, meaning that its variation results in a change not only of the amplitude but also of the pitch and timbre" [6].
- **Liljencrants' measurements** (flue + two reed pipes, a′ = 440 Hz, measured with a strobe tuner to 1-cent accuracy): defines pitch–pressure sensitivity *S = Δc·P/ΔP*. Flue pipes keep an essentially constant S over the useful range (a theatre Tibia has S = 119; narrow principals are much lower, ~22–40 per the table of the "S=" column; S correlates with pipe length/width). The **reed (trumpet-type, flared) behaved more irregularly**. Level is roughly proportional to pressure, flattening at high pressure, probably turbulence loss. Application: a tremulant swing of 3 inWC pp on 12 inWC gives ΔP/P = 0.25, so a Tibia with S = 119 swings ≈30 cents [16]. Reed S-values are not given in the text I could read. **[unsure]** The comparison shows reeds were not well fitted by a constant S.
- **Angster/Pitsch/Zagyva/Miklós (DAGA)** figure, as relayed by Craftsman: measured fundamental frequency of an organ pipe rises with wind pressure, steeply at first then levelling off [24]. I did not see the primary figure. **[unsure]** which pipe type.
- **Hirschberg et al.**: the nonlinearity of the flow explains part of the pressure–frequency correlation; the strong frequency rise at high pressure is mostly the **tongue beating against the lay** (effective stiffening and shortened free length) [27][28].
- **Wind transients matter**: when a key is pressed or released, damped pressure oscillations appear in the windchest. These affect the sound of every pipe on that chest (Angster/Pitsch/Zagyva/Miklós, via Craftsman) [24]. Fraunhofer IBP has published measurements on wind systems showing large pressure drops and fluctuations [31].
- Practical wisdom: reed pitch under heavy load differs from light load; retuning the wire moves the match point without fixing the cause [24].

### 2.9 Temperature (and "reeds and flues drift differently")

All of the following is mostly **[workshop]**: it comes from organ-builder sources (Barnes, Wedgwood, Schroth, Dohring, Skinner) as summarised by Craftsman Pipe Organs [14], plus Pisani's measurements and a patent figure cited there.

- **Flue pipes**: pitch follows the speed of sound in the air column, ≈ **+3 cents/°C**, **≈31 cents per 10 °C** (Austrian patent AT 519468 cited by Craftsman; Liljencrants says "3 cents per centigrade in dry air") [14][16]. Measured warmed flues track the calculated line closely (Pisani 1997, via Sengpiel) [14].
- **Reed tongue alone**: thermal expansion of the brass tongue alone gives ≈ **0.17 cents per 10 °C** (same patent, as cited) [14]. So the tongue is almost temperature-immune. Real reed drift comes from the *resonator coupling*, because the resonator's eigenfrequencies track the speed of sound.
- **Behaviour by construction (Barnes)**: full-length trumpets/chorus reeds follow flues "closely enough to remain quite well in tune" while short-resonator Vox humana, Orchestral Oboe, Clarinet "tend to stay near their tuned pitch while the flues move away" [14]. Schroth: Trumpets and Oboes rise/fall more slowly than flues [14][32]. Dohring (1928) and Wedgwood report short-resonator reeds actually **flatten when warm**, attributing this to tongue behaviour [14]. These accounts disagree on *sign* (slower vs opposite). **[unsure]** The expansion-only explanation is incomplete: thermal expansion changes dimensions while elastic modulus also varies with temperature, so net tongue-frequency drift requires measuring the net material/geometry effect.
- **Consequences for a simulation**:
  - In a cold building, the resonator's air column falls while the tongue barely moves, so the tongue becomes sharp relative to the resonator, and the reed may **break to a higher mode** (Skinner) [14][24].
  - Warm, uneven chambers produce divisions drifting by different amounts (a Kimball 1924 example; swell boxes with closed shades lag) [14].
  - Reeds are retuned at the end of a tuning session because they drift faster *relative to the flues* (Martin Ott) [33]. Reed tuning also wanders at constant temperature due to wire movement [14].
- **Humidity**: affects speed of sound slightly and affects wood/leather. I found nothing quantitative for reeds. **[unsure]**

---

## 3. Implications for Schwellwerk

### 3.1 What sample playback can and cannot do for reeds

Sampling reeds is *easier than sampling flues in some respects* (stable, loop-friendly periodic pulse train, no wind-noise-driven voicing) and *harder in others*:

1. **Loop points**: a reed's steady state is a very rich periodic pulse train. Looping must be period-aligned and pitch-accurate; because the sound is dominated by harmonics up to 5+ kHz with narrow resonator peaks, a loop of ~1–4 periods is usually clean, but any jitter shows as tremolo/roughness. Prefer loops that are an integer number of periods, then add the *natural micro-modulation* (see 3.3) in the playback engine rather than relying on a long loop. **[unsure]** how much natural reed micro-jitter exists. Rucz's simulations give ±10 cents numerical fluctuation vs ±2 cents measured in the dynamic pipe [6], suggesting the real reed is very stable.
2. **Attack samples must include the pre-speech stage and the jump to full speech.** A recorded attack has a pre-speech tone, a pitch transition, and per-partial delays [12][13]. Crossfading a generic attack onto a sustain loop loses this. Use **per-pipe attack samples with pitch-tracked alignment** and a splice point where the pipe is already in full speech.
3. **Release**: for beating reeds the sound stops when the tongue stops, and the resonator rings briefly (a few ms to tens of ms for short cylindrical stops). A reed release is not long; Braasch's data are for attack only so I have no measured numbers. **[unsure]**
4. **Pressure-dependent timbre and pitch** (§2.8) make multi-pressure samples attractive for reeds. Where pitch sensitivity exists, a cheap approximation is to record at 2–3 wind pressures per pipe and interpolate (see 3.4).

### 3.2 Beat the incumbents: temperature/relative-drift model

This is the most concrete, **cheap and audible** opportunity named in the brief ("reeds and flues drift differently").

- Add a **temperature parameter per division/chest** (even a single global value plus an optional per-division offset for enclosed Swell with closed shades).
- Flue pitch offset: Δc_flue ≈ 3.0·ΔT cents (use the exact speed-of-sound formula c ∝ √T, ΔT in kelvin around ~293 K: d(ln c)/dT = 1/(2T) ⇒ 1200·log₂ e /(2·293) ≈ 2.95 cents/K).
- Reed offset: Δc_reed = k_coupling·Δc_flue + Δc_tongue, with **k_coupling a per-pipe/stop parameter** representing measured acoustic frequency pulling. ≈0.5–1 for full-length Trumpet-type and ≈0–0.3 for Vox humana/Clarinet/Krummhorn are provisional design priors inferred from qualitative descriptions, **not published measured ranges**. Permit negative measured drift only where data support it; do not make it a default based only on historical accounts.
- Make k a measurable per-sample-set field in the data format (the sampler might even extract it from two recordings at different temperatures, but those rarely exist).
- Add the **"break to higher mode" failure mode**: if |detuning| exceeds a threshold (tongue ≳ 1–2 semitones sharp relative to the resonator), the reed fails to speak or jumps. This could be used for exceptionally cold-room or badly set up simulation modes, or just as a feature to simulate neglected organs.
- Add **wind-load response**: a global wind-system model (reservoir + regulator + chest pressure drop under load) that outputs per-chest pressure. Flue pitch: S·ΔP/P with S ≈ 20–120 cents per unit relative pressure depending on scale [16]; reeds need their own (per-rank) curve, since reed response is irregular [16][24].

### 3.3 Physical-modelling path (vs pure sampling)

Rucz's work gives a blueprint [4][6][29]. A real-time-feasible reduction:

- **Tongue**: 1–3 modes of a clamped cantilever (modal biquads). Include a **nonlinear stiffness/length change with amplitude and contact** (the contact is what produces beating-reed pulses and the pitch rise at high pressure [27][28]). 3 modes is probably enough, since Rucz states that a single bending mode dominates in experiments [6].
- **Flow**: Bernoulli with a vena contracta α ≈ 0.5–0.6 (use ~0.6 [6]), U = α·S_u(y)·√(2|Δp|/ρ)·sgn(Δp), plus an inertance term (the 2014 model's ρ₀w/S·dU/dt term [29]). S_u(y) should be a table/polynomial derived from tongue-vs-shallot geometry (this *is* where open/closed shallot and curvature enter the model: they set the shape of S_u(y)).
- **Contact**: stiff spring or an event-based collision with restitution; Rucz needed reduced time step during contact for stability [29]. At audio rate this is an implicit/Newton step per sample or a sub-stepped integrator.
- **Resonator**: either (a) precomputed **reflection function r(t)** (inverse FFT of (Z_in−Z₀)/(Z_in+Z₀)), applied by a short convolution, ~3–10 ms truncated window as in Rucz [6], or (b) a digital waveguide (conical = scattering-junction-based, cylindrical = simple delay line + lowpass reflection filter). Option (a) can use Rucz-style 1-D transmission-line modelling to *generate* the reflection function from geometry, with radiation impedance from FEM or Levine–Schwinger and the shallot length correction ΔL_sha [4].
- **Coupling is then an emergent property**: strong for full-length cones, weak for short cylinders. The temperature response (3.2), pre-speech jump, forbidden bands, wind-pressure response, and break-to-octave behaviour all fall out of the model rather than having to be authored. This is the main argument for physical modelling of reeds in particular.
- **Cost**: Rucz ran at fs = 192 kHz with fixed-point iteration per sample [6]. A VPO needs hundreds of simultaneously sounding pipes, so a direct model for all of them is infeasible near-term. Realistic roles: (1) **offline tool** to generate and fill in sample sets (e.g. generate samples at new temperatures/pressures, generate missing pipes, retune regulation), (2) **runtime model for a small number of notes** (solo reed voice), (3) **parameterised "excitation + filter" synthesis** (below).

### 3.4 Hybrid design: sampled source-filter with physically-informed controls

Because reed pitch is set by the tongue and timbre by the resonator (a weakly-coupled source–filter system, §2.4/2.5), a **source–filter** representation is a natural fit and much cheaper than a full model:

- **Source**: shallot pressure pulse train (periodic, from tongue + shallot), described by waveform or a parametric pulse (closure fraction, open fraction, rise/fall times, ringing at ~1.7 kHz-class shallot oscillation [3][11]). Its parameters depend on wind pressure and curvature.
- **Filter**: resonator transfer function H(ω) = T21 + T22/Z_R, per Rucz [4], applied to the source harmonics. Resonator tuning is locked relative to the *pipe pitch* (travelling formants) for normal stops, and *fixed in absolute Hz* for Vox humana [20][30].
- **Analysis from recordings**: invert the process. From a recorded pipe, estimate H(ω) as the spectral envelope with peaks at tube resonances (Vox humana formant at 1.8–4.4 kHz with Q high enough for tens of dB [30]), and the source as the residual pulse train. Then:
  - **Pitch shift / retune without moving formants** (static vs travelling formants), which gives correct temperament/tuning behaviour for reeds, where naive resampling drags the resonances with the pitch and makes the pipe sound wrong. This matters for temperature (3.2) and for tremulants that modulate wind (§3.5).
  - **Vox humana** specifically: keep a formant at ~1.8–4.4 kHz fixed in absolute frequency when retuning/transposing, since that is the whole character of the stop [30][20].
- **Pressure axis**: a per-pipe "pressure" control that crossfades between 2–3 recordings (or morphs source parameters) and shifts pitch by a pipe-specific sensitivity (unknown for reeds; measure it in sample-set creation).

### 3.5 Tremulant and wind modulation

- Tremulants modulate wind pressure, which modulates flue pitch by S·ΔP/P (up to ~30 cents for sensitive pipes, [16]), but reed pitch response should be small (tongue-dominated, special case of weakly-coupled reeds), while reed *amplitude and timbre* still follow pressure. A VPO tremulant therefore should **not apply identical pitch modulation to flues and reeds**: reeds get amplitude/timbre modulation with little pitch wobble, with a stop-specific (coupling-dependent) pitch depth. I did not find measured reed tremulant response, so this is **[unsure]** and a measurement target.
- Wind-system modelling (Angster's wind-pressure transients after key press/release [24]) interacts more strongly with reeds that lie on a shared chest.

### 3.6 Data to capture in sample sets (recommendations)

1. Per pipe: attack with pre-speech stage, steady state, and release. Record at ≥2 pressures if the organ allows.
2. Per stop: temperature at the time of recording (to support the drift model), and wind pressure (inscribed vs measured).
3. Per stop metadata: shallot type (open/closed/French/German/English), tongue thickness/curvature if known, resonator type and length ratio (full/½/¼...), and weights/starters. This enables the coupling-strength heuristic.
4. Impulse/transfer function measurement of the resonator with the tongue clamped (Rucz measured input admittance and mode frequencies of the resonators [4]). This directly gives the filter in the source–filter model.
5. Laser-vibrometer or accelerometer tongue velocity where possible (Rucz's REEDDESIGN project used laser vibrometer signals as the excitation in ReedResonatorSim [4]); it gives the *source* directly.

### 3.7 Priorities (my recommendation)

1. **Do now (cheap, high value)**: per-stop coupling parameter + temperature model for reeds vs flues; per-stop pressure sensitivity; formant-preserving pitch shifting for reeds (static formant for Vox humana).
2. **Do soon**: per-pipe attack handling that preserves pre-speech tone and the per-partial onset delays (free reeds: delays and step [13]); wind-load-driven reed detuning.
3. **Research/long-term**: a reduced real-time physical model for a few simultaneous reed voices (solo stops, pedal reeds), plus an offline pipeline that uses the Rucz-type model to extend sample sets (new temperatures, new pressures, new regulation).

---

## 4. Open questions

1. **Numerical k_coupling values**: how many cents per kelvin do real Trumpets, Posaunes, Oboes, Krummhorns, Vox humanas drift? I found only qualitative statements (slower, flatten, stay) and a theoretical/patent figure for the tongue alone. Measurement: record a reed rank at 2–3 temperatures with a reference flue rank.
2. **Reed pitch–pressure sensitivity in cents per relative pressure change** for beating reeds. Liljencrants says the reed trumpet was irregular but I could not read numbers; Angster et al. (DAGA) have the data (via a figure relayed by Craftsman). The primary paper "Einfluß von Winddruckänderungen auf den Klang von Orgelpfeifen" would answer this.
3. **Open vs closed shallot spectra**: sources contradict in wording (§2.1). The 2014 JASA Angster/Dolde/Peter/Miklós abstract suggests reflection properties of the shallot termination matter. Need full text.
4. **Tremulant effect on reeds**: no data found.
5. **Attack of beating reeds**: Braasch & Ahrens measured only one striking reed (Krummhorn). Trumpet/Posaune attack transients, particularly the pre-speech "tongue frequency" phase vs period, curvature, and pressure rise rate, need measurement. Reed-attack data from Woolley & Campbell is available only through Craftsman's secondary account [12]; the primary paper (clarinet pipe threshold/full speech) should be read.
6. **Release transient of reeds**: nothing found.
7. **Real-time feasibility** of a simplified Rucz-type model: what accuracy does a 1–3 mode, α=0.6 Bernoulli model with a simple reflection filter give vs recordings? Not published, as far as I found.
8. **Source quality**: much of the organ-builder lore (curvature rules, temperature behaviour) reaches me through Craftsman Pipe Organs' web pages, which summarise Barnes, Wedgwood, Hinton, Bonavia-Hunt, Skinner, Monette. I could not verify the primary texts. Treat as **[workshop]** claims.
9. **Free reeds in modern VPO use**: the Walcker/Klais free-reed stops show unique spectra and attacks (§2.7); are there enough sample sets to justify a dedicated free-reed model (Fletcher's model of free reed as a damped harmonic oscillator coupled to a resonator is the standard route [34])? I only saw abstracts for Fletcher's and Cottingham's papers.

---

## 5. Sources

Only links I actually fetched or saw in search results are listed. [n] numbers are used inline. Repeated “See [n]” entries below are intentional cross-references to principal sources, not additional sources.

1. Rucz, P., *Innovative methods for the sound design of organ pipes* (Ph.D. thesis, BME) – http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf (downloaded and read: §2.1.3, §2.3.3, Ch. 8, App. C)
2. Rucz, P., Angster, J., Miklós, A. et al., *Modeling resonators of reed organ pipes* (Fraunhofer publica; snippet via search) – https://www.researchgate.net/profile/Peter-Rucz/publication/298965962_Modeling_resonators_of_reed_organ_pipes/links/56ed980508ae4b8b5e7430cc/Modeling-resonators-of-reed-organ-pipes.pdf?origin=publication_detail and https://publica.fraunhofer.de/documents/N-252444.html
3. Miklós, A., Angster, J., Pitsch, S., Rossing, T. D., *Interaction of reed and resonator by sound generation in a reed organ pipe*, JASA 119(5), 3121–3129 (2006) – https://pubs.aip.org/asa/jasa/article-abstract/119/5/3121/893585/Interaction-of-reed-and-resonator-by-sound (abstract only) and https://doi.org/10.1121/1.2188372
4. See [1]. (Used for general reed-pipe description, resonator modelling and ReedResonatorSim.)
5. Craftsman Pipe Organs, *Why a Reed Pipe's Tongue and Resonator Are Coupled* – https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-tongue-resonator-coupling/
6. Rucz, P., Angster, J., Miklós, A., *Physics-based model of the sound generation by dynamic lingual organ pipes*, DAGA 2022 – https://www.pub.dega-akustik.de/DAGA_2022/data/articles/000321.pdf
7. Craftsman Pipe Organs, *Why Reeds, Flues and Percussions Drift Apart With Temperature* (cites Skinner on reeds breaking to another note) – https://craftsmanpipeorgans.com/pipe-organ-pitch-and-temperament/reeds-flues-percussion-temperature-drift
8. Pykett, C. E., *The Tonal Structure of Organ Reed Stops* (2011) – http://colinpykett.org.uk/reedpipetones.htm
9. Pykett, C. E., *The Vox Humana stop on the Gabler organ at Weingarten Abbey* (2018/2019) – http://colinpykett.org.uk/weingarten-vox-humana.htm
10. See [5], [7].
11. Rossing, T. D., Angster, J., Miklós, A., *Reed Vibration and Sound Generation in Lingual Organ Pipes* (ASA 136th meeting lay-language paper) – https://acoustics.org/pressroom/httpdocs/136th/rossing.htm
12. Craftsman Pipe Organs, *Reed Onset Versus Full Speech* (summarising Woolley & Campbell, Fisk, Wedgwood, Barnes, Hendrickson) – https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-onset-versus-full-speech/
13. Braasch, J., Ahrens, C., *Attack transients of free reed pipes in comparison to striking reed pipes and diapason pipes*, Acustica/Acta Acustica 86, 662–670 (2000) – https://symphony.arch.rpi.edu/~braasj/.inside/.publications/BraaschAhrens2000AttackTransientsOfFreeReedPipes.pdf (downloaded and read)
14. See [7].
15. Craftsman Pipe Organs, *Flue Trebles in Reed Stops* and related search snippets (reeds/flues drift differently) – https://craftsmanpipeorgans.com/organ-pipe-construction/reed-pipe-construction/flue-trebles-in-reed-stops (search snippet only)
16. Liljencrants, J., *Organ pipe sensitivity to pressure* (2011) – https://fonema.liljencrantz.se/pipstiff/pipstiff.html
17. Craftsman Pipe Organs, *Why Retuning a Reed Under Load May Not Cure Pitch Change* – https://craftsmanpipeorgans.com/services/tuning/reed-pitch-change-under-load
18. Hirschberg et al., *Quasi-stationary model of air flow in the reed channel of single-reed woodwind instruments*, Acustica 70(2), 146–154 (1990) – https://research.tue.nl/en/publications/quasi-stationary-model-of-air-flow-in-the-reed-channel-of-single-
19. Cook, J. H., *Reed Timbre and Stop Names* (Organ Historical Society) – https://organhistoricalsociety.org/OrganHistory/works/works20.htm
20. See [8].
21. Craftsman Pipe Organs, *Why a Reed Tongue Is Curved, Not Flat* (summarising Fletcher, Hinton, Bonavia-Hunt, Barnes, Monette, Audsley) – https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-tongue-curvature/
22. Angster, J., Dolde, K., Peter, R., Miklós, A., *The influence of the shallot shape on the sound of Trompete reed pipes*, JASA 135(4 Suppl.), 2244 (2014) – https://doi.org/10.1121/1.4877348 (citation/abstract only)
23. Miklós, A., Angster, J., Pitsch, S., Rossing, T. D., *Reed vibration in lingual organ pipes without the resonators*, JASA 113(2), 1081 (2003) – https://pubs.aip.org/asa/jasa/article-abstract/113/2/1081/545143/Reed-vibration-in-lingual-organ-pipes-without-the (abstract only)
24. See [5], [12], [17].
25. *Vibration characteristics of pipe organ reed tongues and the effect of the shallot, resonator, and reed curvature*, JASA 2000 – https://pubmed.ncbi.nlm.nih.gov/10875390 (title/abstract snippet only from search)
26. See [17] (Mitchell, A Treatise on Theatre Organ Reeds, as relayed).
27. Hirschberg, A. et al., *Flow through the reed channel of a single-reed music instrument* (J. Phys. Colloques, 1990) – https://doi.org/10.1051/jphyscol:19902190
28. Hirschberg, A. et al., *Flow through the reed channel of a single-reed wind instrument* (JASA 88 S1, 1990 abstract) – https://doi.org/10.1121/1.2028716 ; also *Musical aero-acoustics of the clarinet* (J. Phys. IV, 1994) – https://doi.org/10.1051/jp4:19945120
29. Rucz, P., Preukschat, T., Angster, J., Augusztinovicz, F., Miklós, A., *Simulation of the Sound Generation of Lingual Organ Pipes*, DAGA 2014 – https://pub.dega-akustik.de/DAGA_2014/data/articles/000308.pdf
30. See [9].
31. Angster, J. et al., *Design of new wind systems for pipe organs* (Fraunhofer, snippet via search) – https://publica.fraunhofer.de/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/download
32. Schroth, D., *Temperature and the Pipe Organ: A Practical Guide to Achieving Stability* (search snippet) – https://dcschroth.com/2016/04/23/temperature-and-the-pipe-organ-a-practical-guide-to-achieving-stability/
33. Martin Ott Pipe Organ, *Why organ pipes go out of tune with temperature* (search snippet) – https://martinottpipeorgan.com/why-organ-pipes-go-out
34. Fletcher's free-reed model and Cottingham's work (search results only): https://euphonics.org/11-6-1-fletchers-model-for-free-reed-instability ; https://pubs.aip.org/aip/jap/article-lookup/doi/10.1063/1.3563819 ; https://caml.music.mcgill.ca/lib/exe/fetch.php?media=publications:puranik_harmonium_poma_2022.pdf (physical-modelling synthesis of a harmonium, not read)
35. Braasch, J., *Acoustical measurements of expression devices in pipe organs*, JASA 2008 (swell boxes, free-reed Klarinette in tutti; skimmed only) – https://symphony.arch.rpi.edu/~braasj/.inside/.publications/Braasch2008JASA_PipeOrgan.pdf
36. Acoustics Today overview by Angster, *Acoustics of Organ Pipes and Future Trends in the Research* (listed in search results, not read) – https://acousticstoday.org/wp-content/uploads/2021/08/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf
