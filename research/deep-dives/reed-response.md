# Reed response: experimental evidence, voicing, and falsifiable DSP models

**Scope.** Wave-2 deep dive prompted by `research/03-reed-pipe-physics.md` and `research/12-tuning-temperaments.md`. Focus: experimental organ reed data (especially the EU REEDDESIGN project), German/French builder practice, pressure/pitch/spectrum/temperature transfer, tongue–resonator locking and onset, free versus beating reeds, and what measurements can actually justify in Schwellwerk.

**Evidence labels.** **Measured** means a primary source reports instrumentation and observations; it does not imply the sample is representative of all organ reeds. **Model** means a physical or numerical prediction. **Builder evidence** means documented practice or a voicer's empirical account, not a controlled experiment. **Inference** marks a proposed interpretation. Negative statements are bounded by the access described below.

## 1. Main conclusions

1. **Do not collapse all reed pipes into “reed pitch follows the tongue” or “reed pitch follows the resonator.”** Both oscillators matter, and the measured result depends on the tongue construction, shallot, resonator impedance, flow, pressure, and tuning point. The clearest quantitative data located here are for unusual *blown-open free-tongue demonstrators*, not ordinary beating Trumpets. They show strong coupling and a sounding pitch between tongue and resonator frequencies, with the sound closer to the resonator. Conventional stops span weak to strong coupling.
2. **The best primary experimental resource is REEDDESIGN (EU project 286539, 2011–2013),** followed by Rucz's 2015 dissertation and 2016 JASA paper. These document measurements of tongue velocity, boot and shallot pressure, resonator-end sound, and high-speed video. Much of the corpus remains hard to obtain as raw data; available articles are selected case studies.
3. **Pressure changes amplitude and spectrum even when pitch is stable.** The novel dynamic pipe demonstrators stayed within ±3 cents over a broad pressure range but changed fundamental level by 12–15 dB, while their spectral centroid changed. This is not evidence that ordinary beating reeds are similarly stable; it is a useful counterexample to treating pressure response as one scalar pitch coefficient.
4. **Temperature claims in the two earlier notes need a substantial downgrade.** The stated free-brass tongue coefficient of −0.29 to −0.40 cents/°C in note 12 is not supported by the cited organ-reed measurements and appears to conflate modulus and expansion assumptions. The physics formula in that note is also internally inconsistent: for a cantilever, \(f \propto L^{-2}\sqrt{E/\rho}\), while uniform thermal expansion changes \(L\) and thickness together; the net geometric term is not simply \(+0.5\alpha\). The reed's *coupled* temperature coefficient must be measured by stop and pressure. Do not encode numerical per-family coefficients as facts.
5. **Voicing recipes are useful hypotheses, not deterministic transfer functions.** Curvature, tongue thickness, shallot aperture/face, and resonator tuning all interact; the builder literature gives procedural observations, while the experimental literature explicitly reports no simple curvature-to-tone rule. Record the actual geometry and measured outputs rather than labeling a reed “French/open = bright” as if universal.
6. **The most defensible DSP target is a measured, operating-point-dependent response surface.** For each stop/pipe: pressure → (fundamental frequency, level, harmonic envelope, onset trajectory); temperature → frequency and formant shift; and optional resonator transfer function. Interpolate measured surfaces; use physical models to fill gaps only when validated against the corresponding pipe class.

## 2. Source audit and access notes

### 2.1 Existing notes examined

- `research/03-reed-pipe-physics.md`: read in full. Its strong points are the coupling/nonlinear-regime framing and source-filter separation; its weak points are relying on secondary builder summaries for temperature and some voicing claims, and extrapolating the dynamic blown-open reed results to beating reeds.
- `research/12-tuning-temperaments.md`: read through the reed/temperature section and its claims. The listed numerical free-brass and family drift coefficients are much more specific than the primary evidence located supports. The note's own citations for these values point largely to builder/blog sources rather than a measured thermal series on organ reeds.
- No files in `research/deep-dives/` existed before this write.

### 2.2 Key research sources and what they establish

| Source | Access / evidential value | Relevant apparatus/results |
|---|---|---|
| Rucz, *Innovative methods for the sound design of organ pipes*, PhD, BME, 2015. [PDF](http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf) | Thesis PDF indexed and readable; substantial primary measurements/model details. REEDDESIGN results. | Reed pipe work includes resonator impedance/transfer measurements, laser-vibrometer recordings, reed-pipe examples, modelling and ReedResonatorSim. See thesis Chapter 8 and Appendix C; exact pagination should be checked against the downloaded PDF edition before quoting page-specific thesis results. |
| Rucz et al., “Detailed measurements on lingual organ pipes for developing innovative methods and software for the pipe design,” *JASA* 139 (2016). [DOI](https://doi.org/10.1121/1.4950306) | Abstract accessible; primary full article not verified here. | High-speed camera; reed velocity; boot and shallot pressure; sound pressure in shallot and at resonator end; Crumhorn and Vox Humana examples. |
| EU REEDDESIGN project report, *Sound Design of Reed Organ Pipes with Innovative Tools* (2012). [PDF](https://www.ibp.fraunhofer.de/content/dam/ibp/en/documents/Sound%20Design%20of%20Reed%20Organ%20Pipes%20with%20Innovative%20Tools_2012_tcm1021-104891.pdf) | Project report PDF search-indexed; primary project description and measurement illustrations. | Voicing/geometry measurement tools, laser vibrometer, anechoic-room setup. Project sought tongue hardness/elasticity and curvature metrology, design software, and workshop validation. |
| Rucz, Angster & Miklós, “Examination of a novel organ pipe construction with blown open tongue,” DAGA 2016. [PDF](https://pub.dega-akustik.de/DAGA_2016/data/articles/000309.pdf) | Full paper text available via indexed PDF. Primary data; **not** conventional beating pipes. | Three wooden-resonator, blown-open tongue demonstrators; windchest adjustable 50–1100 Pa; two GRAS 46AF microphones; Polytec OFV3001 laser vibrometer at tongue tip; Honeywell pressure sensor; 8-channel DAQ at 40 kHz; automated 8-second notes, repeated three times. |
| Rucz, Angster & Miklós, “Physics-based model of the sound generation by dynamic lingual organ pipes,” DAGA 2022. [PDF](https://www.pub.dega-akustik.de/DAGA_2022/data/articles/000321.pdf) | Full short conference paper available. Model and validation for dynamic pipes only. | Tongue \(f_{t,1}=98.5\) Hz, \(Q=108\); 20–640 Pa simulations; measured threshold ~120 Pa, simulated 100 Pa; measured pitch ±2 cents, simulated ±10 cents; model steady pitch 111 Hz vs measured 108.9 Hz (~33 cents, not 20: see arithmetic note below). |
| Rucz et al., “Modeling resonators of reed organ pipes,” Fraunhofer publica. [record](https://publica.fraunhofer.de/documents/N-252444.html) | Record/snippets; full article not independently audited here. | Resonator modelling; useful for transfer-function and geometry methods, not direct thermal coefficient evidence. |
| Miklós et al., “Interaction of reed and resonator by sound generation in a reed organ pipe,” *JASA* 119 (2006), 3121–3129. [DOI](https://doi.org/10.1121/1.2188372) | Abstract accessible; full text not verified. | Frequency jumps/forbidden regions and shallot/pipe interaction as summarized in note 03; treat numerical interpretations as needing full-paper page/figure confirmation. |
| Miklós et al., “Reed vibration in lingual organ pipes without the resonators,” *JASA* 113 (2003), 1081. [DOI](https://doi.org/10.1121/1.1534101) | Abstract-level access in prior note; not reverified in full. | Tongue motion and self-excitation absent resonator; claims about plucked/blown frequency and subharmonics should remain abstract-level. |
| Plitnik & Angster, “Vibration characteristics of pipe organ reed tongues and the effect of the shallot, resonator, and reed curvature,” *JASA* (2000). [PubMed](https://pubmed.ncbi.nlm.nih.gov/10875390/) | Abstract/title access only. | Directly relevant tongue vibrometry; no full data tables extracted. Important evidence that shallot, resonator and curvature affect vibration, but not a universal voicing recipe. |
| Angster et al., “The influence of the shallot shape on the sound of Trompete reed pipes,” *JASA* 135 (2014), abstract 2244. [DOI](https://doi.org/10.1121/1.4877348) | Conference abstract citation only. | Shallot shape and Trompete reflection/sound; detailed numerical results unavailable in this review. |
| Angster et al., “25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart,” ISMA 2019. [PDF](https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf) | PDF indexed. | Reports practice lacks common reed-resonator design rules; validated hybrid 1-D/3-D FEM method for resonator eigenfrequencies; Vox Humana example. |
| Braasch & Ahrens, “Attack transients of free reed pipes in comparison to striking reed pipes and diapason pipes,” *Acustica* 86 (2000), 662–670. [PDF](https://symphony.arch.rpi.edu/~braasj/.inside/.publications/BraaschAhrens2000AttackTransientsOfFreeReedPipes.pdf) | Readable PDF per note 03. Primary attack measurements, but only one striking-reed stop in their comparison. | Hilbert envelopes, −50 to −5 dB onset metric; three free-reed stops, one Krummhorn, one Principal. Supports specific observed attack contrasts, not all beating reeds. |
| Rucz et al., “Simulation of the Sound Generation of Lingual Organ Pipes,” DAGA 2014. [PDF](https://pub.dega-akustik.de/DAGA_2014/data/articles/000308.pdf) | PDF available; further reinspection needed for page/figure-level numbers. | Nonlinear flow/contact model. |
| Craftsman Pipe Organs, temperature, onset, curvature and coupling pages. [Temperature](https://craftsmanpipeorgans.com/pipe-organ-pitch-and-temperament/reeds-flues-percussion-temperature-drift) · [curvature](https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-tongue-curvature/) · [onset](https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-onset-versus-full-speech/) | Secondary builder synthesis; useful for locating older literature (Skinner, Barnes, Wedgwood, Woolley & Campbell, Fisk), not a substitute for primary controlled datasets. | Historical voicing procedures and thermal observations; source trail must be chased before numerical parameterization. |
| Cook, “Reed Timbre and Stop Names,” Organ Historical Society. [link](https://organhistoricalsociety.org/OrganHistory/works/works20.htm) | Secondary synthesis. | Stop nomenclature/voicing lore; its aperture descriptions do not resolve conflicting claims about “open” and “closed” shallots. |

**Numerical check:** 111.0 Hz versus 108.9 Hz is \(1200\log_2(111/108.9)\approx33.1\) cents. The DAGA 2022 paper's “20 cents” statement (as surfaced in the previous note/search excerpt) may refer to another comparison or be an arithmetic/rounding error; do not repeat it without checking Figure 6 and its exact conditions.

## 3. Experimental data extraction: dynamic, blown-open pipes

These measurements are unusually useful because the paper gives apparatus, units and operating conditions. They are **not** ordinary beating-reed stop measurements, and comparisons below keep that distinction explicit.

### 3.1 Experimental apparatus and pipe geometries

The DAGA 2016 paper used three demonstrators, with a blown-open tongue and **no shallot**. Plexiglass on the pressure tank allowed laser access. The pipes stood on a model windchest supplied by blower, roller valve, bellows, duct and automated valve. The control unit set constant windchest pressure and triggered the valve. Two calibrated ½-inch GRAS 46AF microphones recorded sound; a B&K Nexus 2690-OS2 amplified signals; a Polytec OFV3001 measured tip motion; a Honeywell 163PC01D36 sensor measured pressure inside the tank (DC to about 1 kHz); digitization was 40 kHz. Three 8-second activations, separated by 2 seconds, were recorded. Spectra were resampled/averaged to reduce noise and spectral leakage.

| Demonstrator | Resonator | Physical length / effective length | Effective radius | Tongue natural frequency | Resonator first mode | Sounding fundamental | Q tongue / Q resonator |
|---|---|---:|---:|---:|---:|---:|---:|
| #1 | Straight, open at both ends | 597 / 610 mm | 7.9 mm | 247.8 Hz | 284.4 Hz | 278.4 Hz | 151.8 / 44.2 |
| #2 | Straight, folded in half, both ends side-by-side | 1181 / 1207 mm (table formatting in extracted text is ambiguous; verify original Table 1 before reuse) | 16.0 mm | 127.1 Hz | 143.7 Hz | 139.8 Hz | 218.5 / 62.1 |
| #3 | Conical, folded, one open end | 188 / 170 mm (table extraction ambiguous; original image should be checked) | 9.0–24.4 mm | 98.5 Hz | 110.5 Hz | 108.9 Hz | 108.0 / 50.8 |

The paper's own cent differences (more reliable than reconstructing dimensions from the malformed extracted table): \(f_\mathrm{sound}-f_\mathrm{tongue}\) = +202, +165, +175 cents; \(f_\mathrm{sound}-f_\mathrm{resonator}\) = −37, −48, −25 cents. Thus all three sound between the uncoupled tongue and resonator frequencies, much nearer the resonator. The paper calls this strong coupling and contrasts it with usual free-reed organ pipes, where designers generally avoid such strong coupling and sounding frequency is close to tongue natural frequency.

**Caution:** dimensions above contain extraction/table-layout ambiguities for #2/#3. Use source figure/table image before citing exact geometrical lengths. Frequency, Q and cent-difference rows are legible in the text extraction.

### 3.2 Pressure transfer and timbre transfer

At reference pressure \(p_\mathrm{ref}=400\) Pa, all three demonstrators had the fundamental as their strongest steady-state partial, but envelopes differed substantially:

- Pipe #1: octave weaker than third partial; explanation offered is tongue position near pressure nodes of even resonator modes.
- Pipe #2: even partials much weaker than odd partials; interpreted as destructive interference between the two open ends for even modes.
- Pipe #3: many strong partials, with a local minimum at the ninth harmonic.
- The minimum stable pressure was about 260 Pa for #1 and about 200 Pa for #2/#3. Near #1's threshold the attack was slow/unstable.
- Across the stable pressure region, fundamental amplitude increased by **12–15 dB** as blowing pressure increased. Tongue-vibration amplitude changed over a similar range.
- Pitch deviation across the studied pressure sweep was **less than ±3 cents** for all three pipes. The comparison in the article is that this is on the order of a ±1 °C ambient temperature change for an ordinary labial pipe; it does not imply identical pressure and temperature mechanisms.
- Spectral centroid was computed from the first \(N=20\) harmonics as \(C=\sum_{n=1}^{20}nX(nf_1)/\sum_{n=1}^{20}X(nf_1)\), in units of \(f_1\). The authors report pressure-dependent timbre as unsatisfactory despite pitch stability; amplitude-normalized recordings make that change audible.
- Attack to steady amplitude required approximately **20–50 periods**. Relative harmonic ordering remained similar throughout attack (unlike the staggered partial growth reported for some free reeds).

| Quantity | Reported value | Conditions / apparatus | Meaning and limit |
|---|---:|---|---|
| Windchest operating adjustment | 50–1100 Pa capability | Model wind system; not every reported curve uses full range | Equipment capability, not the stable operating range of every pipe |
| Reference pressure | 400 Pa | Three experimental pipes | Spectrum comparison point |
| Minimum stable pressure | ~260 Pa (#1); ~200 Pa (#2/#3) | Demonstrators | Near threshold, #1 attack unstable |
| Fundamental pitch variation | <±3 cents | Pressure sweep, each demonstrator | Strong evidence for this construction only |
| Fundamental level variation | +12–15 dB | Stable pressure increase | Pressure changes loudness greatly without correspondingly large pitch movement |
| Attack settling | ~20–50 periods | Demonstrators | In seconds, depends on pitch; not a universal organ reed attack time |
| Digitization | 40 kHz | 8-channel A/D | Upper spectral detail constrained by setup/analysis choices |

### 3.3 Model validation and interpretation

The DAGA 2022 dynamic-pipe model measured tongue natural frequency \(98.5\) Hz and \(Q=108\), with experimental threshold around 120 Pa and simulated threshold 100 Pa. The pressure rise in the model was exponential with 45 ms time constant, matching the measured rise. Reported measured steady pitch was 108.9 Hz; model output 111.0 Hz; observed pitch stability was ±2 cents and simulated ±10 cents over 20–640 Pa. This is promising reproduction of a *specific* dynamic free-tongue pipe, but:

- pitch agreement is not enough: the 33-cent baseline discrepancy (arithmetic above) and ±10-cent simulated excursions are perceptually meaningful;
- pressure-dependent spectral-envelope mismatch is acknowledged in the 2016 work;
- extrapolation to a beating tongue closing on a shallot is unjustified without contact/flow and measurements;
- “no shallot” removes exactly the closure pulse and contact mechanics central to many Trumpet/Posaune tones.

## 4. Conventional reed response: what is measured and what is not

### 4.1 Tongue versus resonator: avoid universal oscillator labels

A reed pipe has at least three coupled subsystems: the tongue/shallot valve, nonlinear airflow, and resonator acoustic impedance. A useful minimal distinction is not merely “source versus filter” but **coupling regime**:

- In weakly coupled constructions (often short-resonator Vox Humana / some free-reed ranks), tongue frequency largely sets \(f_0\); resonator impedance shapes harmonics and can pull frequency modestly.
- In strongly coupled constructions (many Trumpet-like systems; the demonstrators above), acoustic loading materially alters tongue motion and frequency. A single resonator eigenmode can dominate speech, and pitch can jump between branches as tuning crosses resonance.
- Shallot shape changes the acoustic boundary and flow area, so it affects both excitation and resonator loading. It cannot always be treated as a downstream passive EQ.

Miklós et al. (2006) report abrupt jumps between below- and above-resonance branches with forbidden frequency regions as tongue tuning is changed. The earlier note's concise “jumps just below to just above” is a useful qualitative description, but exact jump size and which branch is stable depend on the tested configuration. Full article access is needed to reproduce its figure-level data. A full-length Trumpet and a short Krummhorn should not share a generic “resonator pull coefficient.”

### 4.2 Tongue movement, pressure, and beating

For the beating reed, tongue-to-lay impact is a non-smooth, pressure-dependent boundary condition. At low pressure a pipe may fail to speak or remain in a weak/pre-speech state. With increased pressure, the tongue motion grows, closure timing changes, the effective free vibrating segment changes, and impact can stiffen the apparent oscillator. This makes pitch-versus-pressure potentially curved or discontinuous rather than a constant cents-per-relative-pressure slope.

The often repeated claim “high-pressure pitch rise is mainly beating against the lay” traces to single-reed/organ-reed aerodynamic work and secondary summaries; it is plausible but should not be used as a universal coefficient. For each pipe, distinguish:

1. windchest pressure (the imposed operating variable);
2. boot pressure (possibly time-varying with wind-system impedance);
3. pressure in/near shallot (oscillatory, phase-dependent);
4. radiated sound level;
5. fundamental frequency and spectral centroid.

Without synchronized pressure and tongue-velocity recording, a pressure–pitch curve alone cannot identify whether observed movement is due to flow, contact, resonator pulling, or wind supply sag.

### 4.3 Spectral transfer and resonator measurement

REEDDESIGN's central practical insight is to combine source observation and resonator characterization:

- Measure tongue motion/velocity with a laser vibrometer, synchronized with pressure and acoustic output.
- Measure resonator input impedance/admittance or transfer function separately (with excitation and boundary conditions documented).
- Compare the free/isolated tongue spectrum, shallot pressure spectrum, and radiated sound. The source-filter factorization is a useful approximation in weak coupling; in strong coupling, changing resonator impedance also changes tongue motion, so the factorization is not invariant.

Rucz's ReedResonatorSim uses either measured laser-vibrometer excitation or a simulated excitation, then applies a resonator transfer function to calculate output. It is valuable for offline resonator design and controlled comparisons. It is **not** a complete attack or nonlinear pipe model; using a fixed excitation while changing resonator geometry cannot capture feedback-induced changes in the reed.

## 5. Beating versus free reeds: measured contrasts with caveats

### 5.1 Construction terminology

- **Beating/striking tongue:** closes onto the shallot/lay; typical Trumpet, Posaune, Oboe, Krummhorn, Vox Humana constructions.
- **Free/durchschlagend tongue:** passes through its aperture without closure contact, like harmonium/accordion; some historical and German-style Clarinette, Cor anglais, Physharmonika registers.
- Stop name alone is not reliable. “Oboe” is ordinarily a beating reed in many British/French instruments, but historical/regional free-reed examples exist. Label a sampled stop by observed construction, not stop name.
- A woodwind “single reed” may alternate between non-contact and contact with its lay across dynamics; that is not automatically equivalent to an organ free reed.

### 5.2 Direct attack comparison

Braasch & Ahrens (2000) measured three free-reed stops (Klais Klarinette 8′, Walcker Clarinette 8′, Cor anglais 8′), one striking-reed Krummhorn, and one Principal. Their reported attack definitions and result details are in `research/03-reed-pipe-physics.md` §2.7. Important interpretation:

- Their free-reed partial envelopes had delayed upper partials and a distinctive “step” in attack; Krummhorn partials began almost simultaneously and had the shortest attack in that sample.
- “Free reeds are slower” is too broad. Rise time depended on register and comparison; missing chiff and upper-partial delay can make a free reed feel sluggish even if its measured envelope rise is not always longer.
- One Krummhorn does not characterize Trumpet, Posaune or Oboe beating-reed attacks.
- The REEDDESIGN project report describes a reed attack in which partial onsets are nearly parallel and the transient is fast, likely a different conventional reed/configuration. This is not necessarily a contradiction with Braasch: sample, stop, onset metric and source are different. It is evidence against a universal attack template.

### 5.3 What needs reconciliation

The previous note combines “pre-speech tone at tongue frequency for ~10 cycles” (secondary account of Woolley & Campbell) with Braasch's free-reed multi-partial attack and a 2014 simulated 180 ms time to contact. These describe different pipes and measures:

- pre-speech frequency persistence: potentially a specific clarinet/reed pipe threshold-to-full-speech phenomenon;
- per-partial envelope growth: measured free-reed versus Krummhorn comparison;
- time to first shallot impact: model-specific and unvalidated;
- period count: more portable than milliseconds, but must be reported with the pipe's \(f_0\) and pressure ramp.

Do not synthesize a mandatory “10-cycle tongue-frequency prelude” for all reed stops. Capture actual note-on trajectories per pipe or classify a stop only after measurement.

## 6. Temperature: audit and corrected treatment

### 6.1 What is robust

For an air-column resonance, \(f\) is approximately proportional to sound speed, hence \(d c_\mathrm{pitch}/dT \simeq +2.9\) cents/°C near 20 °C (small correction for pipe expansion). This is broadly established for flues and also applies to the **acoustic eigenfrequencies of a reed resonator**. It does not directly give the sounding pitch of a coupled reed.

For an uncoupled tongue, the relevant relation is approximately
\[
f_t \propto \frac{t}{L^2}\sqrt{\frac{E(T)}{\rho(T)}}.
\]
Differentiating requires temperature coefficients for elastic modulus, density, and dimensions of the actual alloy/tongue. A coefficient cannot be inferred from brass linear expansion alone. Tongue curvature, clamping, tuning-wire contact and stress state also matter.

### 6.2 Claims that remain weak

`research/12-tuning-temperaments.md` gives −0.29 to −0.40 cents/°C for an uncoupled brass tongue and then numerical family bins (short reeds approximately −0.3 to +0.3; full reeds +0.5 to +1.3 cents/°C). The current cited chain is builder/blog synthesis and a patent figure, not a traceable controlled temperature experiment across organ reed ranks. Meanwhile `research/03` describes the tongue-only change as only 0.17 cents per 10 °C, an order of magnitude smaller and opposite in scale. These cannot both be treated as established. The methods/assumptions behind the 0.17-cents/10 °C value were not recovered; neither coefficient should be hardcoded as truth.

Builder accounts also conflict on sign: some say full-length reeds track flues but lag; others report short reeds flatten warm; others describe reeds simply staying near their tuned pitch while flues sharpen. These observations could coexist for different coupling strengths and tuning branches, but no retrieved multi-temperature dataset establishes the mapping.

### 6.3 Falsifiable thermal experiment

Use at least one long Trumpet, one short Vox Humana/Krummhorn, one free-reed Clarinette, plus a flue reference. Record at three or more stabilized temperatures (e.g. 15, 20, 25 °C) with temperature measured at the pipe/resonator and wind, not just the room. Hold pressure constant and also measure a second pressure. At each state:

- estimate \(f_0\) and every resolvable partial with confidence intervals;
- record boot pressure, local air temperature, humidity, and pitch reference;
- measure resonator transfer/eigenfrequencies independently at each temperature;
- capture tongue motion if practical and track whether coupling branch changed;
- repeat heating and cooling to test hysteresis and thermal lag.

**Predictions to test:** flue reference slope near +2.9 cents/°C; uncoupled tongue slope measured directly; reed \(f_0\) slope lies between tongue and resonator slopes only in a smooth stable coupling regime; near a mode jump it may be nonlinear/discontinuous. A hypothesis that “full-length reeds always have positive but smaller slope” is falsified by a reproducible non-positive slope in multiple full-length Trumpets under controlled conditions.

## 7. Voicing practice versus measurements

### 7.1 Procedure-level builder claims

The secondary builder literature and historical treatises describe adjustment of:

- tongue curvature/“curve” and the contact progression;
- tongue thickness, mass/weights, and free length;
- tuning wire position;
- shallot aperture shape and width (including “open/French” and “closed/German/English” labels);
- leather or other facing on the shallot;
- resonator length, taper, flare, slots/curls/caps;
- boot/toe/pressure regulation and, on large reeds, starters.

Common procedural claims include: a flat tongue may seal/slap; increasing curve can increase power but delay speech; too much curve can leak excessively or fail to speak; abrupt contact can make tone harsh; aperture and closure alter pulse sharpness/harmonics; leather facing tends darker than bare metal. Treat these as workshop heuristics with historical value—not universal monotonic relationships.

### 7.2 What experimental evidence says about recipes

- The 2000 JASA vibrometry study explicitly concerns effects of shallot, resonator and curvature, and the prior note reports Plitnik & Angster found no simple curvature-to-speech/stationary-sound relation. Thus a “more curve = X dB/brighter” scalar rule is not justified.
- REEDDESIGN's project goal included a demonstrator to measure tongue curvature and a material tester for elasticity/hardness. This is significant: voicers' input variables were not reliably quantified by visual judgment alone.
- The 2014/2016 measurements show tongue position relative to resonator pressure nodes can suppress particular partials; geometry changes can therefore alter spectrum through mode placement, not just pulse shape.
- REEDDESIGN / DAGA results show resonator design rules of thumb do not fully exploit the resonator; Fraunhofer's 2019 review says there are no common rules for resonator design and uses validated 1-D + 3-D FEM methods.
- Shallot-opening claims in Cook/Pykett/Craftsman appear contradictory (“open” gives more fundamental vs broader harmonics; “closed” emphasizes upper partials vs suppresses extremes). This may reflect different definitions (aperture length, width, wedge taper, tongue closure fraction), different stops, and different pressure/curvature. Without standardized geometry and matched operating point, labels are not comparable.

### 7.3 Better experimental record for a voicing operation

For every before/after adjustment, log: tongue material/alloy and thickness; free length; mass/weight; curvature profile measured along tongue (not just a single gap); shallot aperture width/length/taper and facing; resonator dimensions; wind pressure and temperature; tuning-wire position; boot/shallot pressure; calibrated SPL; tongue velocity; onset; steady \(f_0\), harmonics and spectral centroid. Change one variable at a time, then repeat at two pressure points. Include at least three repeat activations to estimate variability.

| Voicing variable | Builder hypothesis (not guaranteed) | Measurement that could falsify/quantify it |
|---|---|---|
| Tongue curvature | Controls closure progression, power, attack and tone; extremes cause slap/leak/failure | Profile metrology + synchronized tongue displacement/velocity, closure timing, flow/pressure and SPL |
| Tongue thickness / mass | Changes stiffness/inertia, loudness, fundamental balance and attack | Tongue modal frequency/Q plus same-pipe pressure sweep before/after; control free length and curvature |
| Shallot aperture width/shape | Changes available flow, pulse shape and harmonic content | 3D aperture geometry + \(U(t)\)/pressure and radiated harmonic envelope at fixed pressure |
| Leather facing | Damps/contact softens, often described as darker | Controlled replaceable facing; measure contact impulse, high-frequency spectrum and decay |
| Resonator length/taper | Tunes modes/formants and feedback, can pull pitch | Measured input impedance and coupled pitch/spectrum versus tuning-wire sweep |
| Tuning wire | Shortens free length and raises tongue pitch; may cross locking branches | Fine frequency sweep with vibrometry; detect jumps/hysteresis and simultaneous resonator-mode alignment |

## 8. Pressure/pitch/spectrum model and falsifiable DSP mappings

### 8.1 Measurements required per sampled pipe

At minimum, capture stable operation at 3–5 pressure values spanning realistic pianissimo-to-forte range, with a slow controlled pressure ramp up and down:

| Output | Estimate | Preserve |
|---|---|---|
| Pitch | \(f_0(P)\), cents relative to reference | up/down sweep, onset vs steady state, confidence interval |
| Level | calibrated RMS/SPL by fundamental and broadband | mic distance/orientation and gain |
| Spectrum | partial amplitudes/phase or spectral envelope | per-harmonic amplitudes, centroid, noise floor |
| Exciter | tongue displacement/velocity if available | vibrometer calibration and position |
| Pressure | windchest and boot; shallot pressure if available | sensor bandwidth and location |
| Onset | per-partial envelope and instantaneous frequency | valve timing and pressure-rise curve |
| Temperature | pipe/resonator/tongue environment | thermal equilibrium and humidity |

Pressure should be in Pa (and optionally in. w.c.; \(1\) in. w.c. ≈ 249.1 Pa). Do not report only “wind pressure” without sensor location. For hysteresis, run both ascending and descending pressure sweeps and hold points long enough to reach steady state.

### 8.2 Candidate mappings

**Tier 1: directly data-driven, safe.** Store monotone or piecewise-linear tables:
\[
P \mapsto \{\Delta c,\; G,\; E_1,\ldots,E_N,\; \tau_\mathrm{onset},\; \text{noise}\}.
\]
Interpolate between measured pressure layers; do not extrapolate past measured threshold or high-pressure limit. Preserve fixed recorded attacks for each pressure layer or crossfade aligned envelopes. This does not claim a physical mechanism and is immediately falsifiable by held-out pressure recordings.

**Tier 2: measured source/filter factorization.** Estimate a resonator envelope \(H(f)\) and a source residual from vibrometry/shallot measurements. Permit pressure to modify the source pulse and resonator state separately. Validate the reconstruction on a held-out pressure and note. If changing pressure changes tongue velocity and resonator loading jointly, a fixed \(H\) will fail; retain a pressure-indexed filter or use Tier 1 instead.

**Tier 3: reduced physical model.** For a beating reed, use a tongue modal oscillator, geometry-based useful area \(S_u(y)\), nonlinear Bernoulli flow, contact against lay, and resonator waveguide/reflection function. Validate not only spectrum but:
- threshold pressure;
- pressure ramp and speech delay in cycles;
- pitch-versus-pressure up/down hysteresis;
- contact timing and tongue-velocity waveform;
- partial-level curves and noise;
- mode jumps when wire tuning crosses resonator resonance.
Do not promote a one-mode dynamic free-reed model to beating reeds without adding contact and demonstrating these tests.

### 8.3 Explicit hypotheses for Schwellwerk

1. **Pressure response is multi-output, not a pitch-only scalar.** At fixed temperature, measured \(\Delta c(P)\), loudness \(G(P)\) and centroid \(C(P)\) will have different slopes. **Falsifier:** across a rank, all three collapse to a single affine function of relative pressure with residual below measurement noise.
2. **Coupling predicts temperature slope only after independent tongue and resonator slopes are known.** A fitted coupling coefficient should predict a held-out temperature recording better than stop-family labels alone. **Falsifier:** fitted coefficient fails across temperatures or changes strongly with pressure/tuning branch.
3. **Locking branches predict discontinuities, not a smooth generic drift.** Fine wire tuning with resonator fixed can reveal frequency plateaus/jumps and possibly hysteresis. **Falsifier:** adequately resolved sweeps show smooth continuous frequency across multiple resonances in a supposedly strongly coupled pipe.
4. **Attack class should be per construction/pipe, not “reed.”** Free-reed and beating-reed attacks may differ in per-partial onset, but within-class diversity can be as large as between-class diversity. **Falsifier:** blinded classifier using tongue/contact construction cannot predict per-partial attack metrics above chance across a representative sample.
5. **A static filter is valid only in weak coupling.** If the measured tongue source waveform remains invariant as resonator is changed, source/filter is justified. **Falsifier of fixed-source model:** tongue velocity or closure changes significantly when swapping resonator/impedance, at equal pressure.
6. **Temperature transfer can be modeled via measured component slopes.** For a pipe with no mode jump, coupled \(f_0(T)\) should be predicted from separately measured tongue and resonator frequency/impedance. **Falsifier:** unexplained drift/hysteresis remains after local temperatures and pressure are controlled.

## 9. Earlier-claim audit

| Earlier note claim | Verdict | Correction / reason |
|---|---|---|
| “Two oscillators in series”; tongue sets pitch, resonator shapes spectrum | **Useful abstraction, conditional** | Strongly coupled pipes violate a fixed-source/filter split. Use coupling regime and operating point. Dynamic demonstrators sound 25–48 cents below resonator mode but 165–202 cents above isolated tongue frequency. |
| \(Q\approx100\) for a tongue | **Measured for particular examples** | DAGA demonstrators report 108–218.5; do not generalize to all tongue geometries/materials. |
| Open/closed shallot spectral recipes | **Conflicted, low confidence** | Definitions and geometries vary; no reconciled controlled dataset recovered. Parameterize geometry, not label. |
| More curve = slower start/more power | **Builder heuristic, not law** | Primary work reports coupled effects and no simple relation. Measure curvature profile and output. |
| Tongue frequency has a specific temperature coefficient | **Not established by retrieved reed experiments** | Note 12's −0.29 to −0.40 cents/°C conflicts with note 03's 0.17 cents/10 °C and depends on alloy/material coefficients. Re-derive from verified \(E(T)\), geometry and density, then measure. |
| Full-length reeds drift +0.5 to +1.3 cents/°C; short reeds −0.3 to +0.3 | **Remove as factual defaults** | No primary controlled organ-reed thermal series found. Builder accounts disagree on sign. |
| Pressure strongly affects ordinary beating-reed pitch/timbre | **Qualitatively plausible; quantify per pipe** | The dynamic demonstrators show large level/timbre changes but <±3 cents pitch. They are not beating reeds. Do not cite them as evidence of conventional reed pressure-pitch sensitivity. |
| Pressure-pitch slope can use constant \(S\) | **Not for reeds without data** | Prior Liljencrants note says reed response irregular; the primary numbers were not recovered. Fit curve, include direction and pressure range. |
| Pre-speech tone lasts ~10 cycles for reeds | **Pipe-specific secondary report** | Not corroborated as universal; measured attack results differ among stops. |
| Beating reeds attack fastest; free reeds slower | **Overgeneralized** | Braasch's one Krummhorn was fast, but register and partial timing matter; REEDDESIGN describes fast parallel partial onset in another reed. |
| Typical reed release is a few ms to tens of ms | **Unsourced estimate** | No measured release dataset located; treat as open question. |
| Resonator/filter spectrum may be estimated independently | **Good in weak coupling only** | Strong coupling changes tongue dynamics when impedance changes. Compare measured excitation before using fixed filter. |
| Temperature model with \(k_\mathrm{coupling}\) priors 0–1 | **Possible engineering prior, not measured calibration** | Label as tunable hypothesis; do not claim per-stop numbers are empirically supported. |

## 10. Data and access gaps

1. Full REEDDESIGN raw synchronized recordings (vibrometer, pressure, microphone) were not located. Search result pages establish the project and publication, but no public raw dataset or complete parameter sweeps were retrieved.
2. The full 2016 JASA article was not verified from an accessible primary copy; only its abstract and the DAGA demonstrator paper were available. Obtain through institutional access/library before quoting detailed Crumhorn/Vox Humana figure values.
3. The original 2000 JASA vibrometry article was available only at abstract/title level via PubMed. It is a priority for full-text retrieval because it directly addresses shallot/resonator/curvature.
4. The 2006 JASA reed-resonator interaction article was abstract-level in the prior note. Exact axis units, sample geometry, pressure and forbidden-band ranges need full text and figures.
5. German-language builder literature: secondary pages cite Hinton, Bonavia-Hunt, Barnes, Skinner and Wedgwood, but exact editions/pages and original German technical sources were not recovered. No fabricated page references are supplied here.
6. French literature search gap: no primary French experimental reed-voicing source with pressure/temperature tables was located in this pass. “Open/French” shallot nomenclature is not evidence that all French builders used a geometrically uniform type.
7. No quantitative conventional beating-reed thermal series, pressure-response table, or release-transient corpus located. Those are high-value experiments, not settled facts.
8. Dimension extraction from the DAGA 2016 PDF table is partly malformed for physical/effective lengths of pipes #2/#3. Use the original page image before quoting those dimensions.
9. Exact page/figure numbers for the 2015 dissertation have not been added because a stable page-image/text mapping was not available in this pass. Chapter/appendix locations are given; verify PDF pagination before final citation.

## 11. Prioritized follow-up

1. Retrieve full JASA 2000 and 2016 papers, plus full JASA 2006 paper; transcribe apparatus and every graph axis/figure number.
2. Download and inspect the dissertation PDF locally for Chapter 8 and Appendix C, extracting exact page references for resonator transfer and REEDDESIGN excitation measurements.
3. Search German terms and catalog records: *Zungenpfeife*, *Zungenansprache*, *Zungenstimme*, *Zungenkrümmung*, *Kehle/Kehlform*, *Aufschlagzunge*, *durchschlagende Zunge*, *Winddruckabhängigkeit*, *Zungenresonator Kopplung*. Trace citations in Angster/Rucz papers into German dissertations and builder technical reports.
4. Search French terms: *anche d’orgue*, *anche battante*, *anche libre*, *anche à larmes*, *anatomie de l’anche*, *pression du vent*, *tuyau à anche*, *harmoniques anche*. Separate historical craft descriptions from controlled measurements.
5. For Schwellwerk, build a repeatable capture protocol before implementing a thermal or pressure reed DSP: fixed calibrated microphones, pressure taps at chest and boot, temperature probes at reed/resonator, laser vibrometer if available, 96 kHz audio, pressure sweeps both directions, at least 3 repeats.

## References

1. Rucz, P. *Innovative methods for the sound design of organ pipes*. PhD thesis, Budapest University of Technology and Economics, 2015. http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf
2. Rucz, P. et al. “Detailed measurements on lingual organ pipes for developing innovative methods and software for the pipe design.” *JASA* 139 (2016). https://doi.org/10.1121/1.4950306
3. Rucz, P., Angster, J. & Miklós, A. “Examination of a novel organ pipe construction with blown open tongue.” DAGA 2016. https://pub.dega-akustik.de/DAGA_2016/data/articles/000309.pdf
4. Rucz, P., Angster, J. & Miklós, A. “Physics-based model of the sound generation by dynamic lingual organ pipes.” DAGA 2022. https://www.pub.dega-akustik.de/DAGA_2022/data/articles/000321.pdf
5. European FP7 REEDDESIGN, *Sound Design of Reed Organ Pipes with Innovative Tools* (2012). https://www.ibp.fraunhofer.de/content/dam/ibp/en/documents/Sound%20Design%20of%20Reed%20Organ%20Pipes%20with%20Innovative%20Tools_2012_tcm1021-104891.pdf
6. Angster, J. et al. “25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart.” ISMA 2019. https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf
7. Miklós, A. et al. “Interaction of reed and resonator by sound generation in a reed organ pipe.” *JASA* 119 (2006), 3121–3129. https://doi.org/10.1121/1.2188372
8. Miklós, A. et al. “Reed vibration in lingual organ pipes without the resonators.” *JASA* 113 (2003), 1081. https://doi.org/10.1121/1.1534101
9. Plitnik, G. & Angster, J. “Vibration characteristics of pipe organ reed tongues and the effect of the shallot, resonator, and reed curvature.” *JASA* (2000). https://pubmed.ncbi.nlm.nih.gov/10875390/
10. Angster, J. et al. “The influence of the shallot shape on the sound of Trompete reed pipes.” *JASA* 135(4 Suppl.) (2014), abstract 2244. https://doi.org/10.1121/1.4877348
11. Braasch, J. & Ahrens, C. “Attack transients of free reed pipes in comparison to striking reed pipes and diapason pipes.” *Acustica* 86 (2000), 662–670. https://symphony.arch.rpi.edu/~braasj/.inside/.publications/BraaschAhrens2000AttackTransientsOfFreeReedPipes.pdf
12. Rucz, P. et al. “Simulation of the Sound Generation of Lingual Organ Pipes.” DAGA 2014. https://pub.dega-akustik.de/DAGA_2014/data/articles/000308.pdf
13. Rucz, P. et al. “Modeling resonators of reed organ pipes.” Fraunhofer publica record. https://publica.fraunhofer.de/documents/N-252444.html
14. Craftsman Pipe Organs. “Why a Reed Pipe's Tongue and Resonator Are Coupled.” https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-tongue-resonator-coupling/
15. Craftsman Pipe Organs. “Why Reeds, Flues and Percussions Drift Apart With Temperature.” https://craftsmanpipeorgans.com/pipe-organ-pitch-and-temperament/reeds-flues-percussion-temperature-drift
16. Craftsman Pipe Organs. “Why a Reed Tongue Is Curved, Not Flat.” https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-tongue-curvature/
17. Craftsman Pipe Organs. “Reed Onset Versus Full Speech.” https://craftsmanpipeorgans.com/pipe-organ-acoustics/reed-onset-versus-full-speech/
18. Cook, J. H. “Reed Timbre and Stop Names.” Organ Historical Society. https://organhistoricalsociety.org/OrganHistory/works/works20.htm

