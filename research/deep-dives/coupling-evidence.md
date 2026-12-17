# Does laboratory pipe synchronization extrapolate to real ranks?

**Deep dive for Schwellwerk — evidence audit, not a design endorsement**

## Bottom line

There is good direct evidence that *two specially prepared, small flue pipes* can mutually frequency-lock through radiated sound when close and nearly tuned. There is also strong foundational evidence that shared wind systems carry pressure transients and that one pipe can alter another's wind supply. Those facts do **not** yet establish the magnitude, prevalence, or useful DSP law of mutual locking among ordinary full-scale ranks in an installed organ.

The available synchronization experiments are purpose-built pair experiments in anechoic rooms, with adjustable stopped pipes, controlled detuning, carefully held wind, and microphone geometry chosen to identify interference. The 2006 pair was a “miniature organ” experiment: roughly 37 × 48 mm stopped pipes, fundamental about 170 Hz, mean pressure 160 Pa, and a 10–25 mm transition from locking to beating at 0.7 Hz detuning. The 2013/2016 distance study used smaller 720 Hz stopped pipes, varying separation from 1 to 400 mm. Neither is a survey or controlled intervention on installed, full-scale ranks, and neither demonstrates that a sampled or modeled organ needs a universal per-pipe phase-locking DSP.

Conversely, it would be too strong to say the laboratory results are irrelevant. The self-sustained jet/resonator mechanism is shared by full-size flue pipes; the same studies report distance-dependent tongues and measurable phase/interference signatures, and organ builders have long arranged pipes with interaction in mind. The valid conclusion is **mechanism plausibility plus laboratory proof of principle, with an important scale-up evidence gap**.

### Confidence labels used here

* **Directly measured:** recorded in an experiment described by the source.
* **Model result:** follows in an idealized coupled-oscillator model, not itself a full-organ measurement.
* **Builder/practice report:** valuable operational knowledge, usually without controlled measurements or effect-size estimates.
* **Extrapolation:** physically plausible inference not directly validated at rank scale.
* **Unknown / null:** not established by evidence located here; absence of evidence is not proof of no effect.

## What counts as “extrapolates”?

The relevant target is not “can two pipes synchronize?” but: for ordinary flue ranks, under normal wind, tuning, placement, room, and registration, do neighbouring pipes couple strongly and consistently enough to produce a measurable and audible change beyond (a) linear acoustic interference, (b) shared wind-pressure modulation, (c) the pipe's own attack transient, and (d) ordinary tuning scatter? A useful claim additionally needs a calibrated range of detuning and distance, directionality, rank/voicing dependence, and reproducible effect sizes.

These are separate phenomena:

1. **Radiated acoustic mutual entrainment:** sound from an oscillating pipe perturbs a neighbour's jet/mouth; can alter phase and instantaneous frequency and, in the lock region, collapse two frequencies to one.
2. **Shared pneumatic coupling:** pipes load a common pallet box, tone channel, trunk, or regulator; pressure changes alter flow, pitch, amplitude, and attack. It does not by itself imply phase synchronization.
3. **Ordinary far-field interference:** independent tones sum at a microphone/listening position. It creates beating or spatial cancellation without changing either pipe's oscillator frequency.
4. **Intra-pipe mode locking:** a single pipe's harmonics settle into harmonic relations; not evidence that different pipes lock.
5. **Transient entrainment:** an already sounding pipe changes a neighbour's startup/speech; plausible but not quantified for actual ranks in the sources located.

Confusing these leads to especially risky implementation claims: “the pipes beat less after a second” is not, by itself, proof that their frequencies converged; and an SPL dip at a microphone is not, by itself, proof of anti-phase oscillator locking.

## Primary experimental evidence

| Study / source | Apparatus and manipulated variables | Reported numerical result | What it establishes—and does not |
|---|---|---|---|
| Abel, Bergweiler & Gerhard-Multhaupt, “Synchronization of organ pipes: experimental observations and modeling,” *JASA* 119 (2006), 2467–2475; open full text [arXiv physics/0506094v2](https://arxiv.org/html/physics/0506094v2) | Purpose-built Schuke miniature-organ pipes; stopped, adjustable-length rectangular bodies, 37 × 48 mm internal cross-section, 7 mm cut-up, 0.4 mm flue; one pair tuned near E3/F3 (~170 Hz); mean wind 160 Pa, measured foot-pressure SD 6 Pa/10 s; anechoic room; fixed pipe and stepped detuning; common microphone on centerline. For pair test, a mouth wedge silenced the reference pipe while retaining its air consumption to estimate uncoupled frequency. | A clear \u0394\u03bd=0 locking plateau versus uncoupled detuning, saddle-node-like edges; at zero detuning, fundamental amplitude at center microphone fell sharply, interpreted as anti-phase radiation rather than oscillation death. At fixed 0.7 Hz detuning: far apart, two sharp peaks (half-width ~0.1 Hz); nearer, broadened “hump” (~1 Hz) with beat peaks; at 10 mm a single sharp locked peak; 15 mm intermittent bursts; 25 mm beating. Figures 6–10 and §§III.C–D. | Direct proof of mutual synchronization in this pair apparatus and of a distance-sensitive transition. The ~1 Hz “hump” is explicitly **not** a measured universal lock width: the paper says it could not determine whether wind noise, vortex fluctuations, or critical fluctuations caused it. Miniature stopped-pipe result; not a full-scale rank. |
| Abel et al. (2006), loudspeaker control | One stopped pipe at 168.3 Hz, equal-SPL loudspeaker at 81.5 dB, speaker stepped by 0.1 Hz every 40 s, microphone 15 cm from source midpoint. | Lock plateau \u0394\u03bd=0 across asymmetric interval \u0394f \u2208 (−0.3, +1.1) Hz within stated resolution; phase/interference changed through plateau. | Shows an imposed acoustic signal is sufficient to entrain this pipe. It does **not** establish mutual-pipe coupling strength: loudspeaker radiation field, source impedance, geometry, and equal SPL differ from a neighbouring organ pipe. Useful causal control for radiated path. |
| Fischer, Bergweiler & Abel, “The Arnold-Tongue of Coupled Acoustic Oscillators,” arXiv:1311.5797v1 (2013), open full text [arXiv](https://arxiv.org/html/1311.5797v1); related JASA paper Fischer, Bader & Abel (2016), doi [10.1121/1.4964135](https://doi.org/10.1121/1.4964135) | Two identically constructed stopped miniature pipes, tuned ~720 Hz, on movable bar; detuning scan 680–760 Hz (depending distance), step 0.5 Hz; separations 1, 10, 30, 50, 75, 100, 200, 300, 400 mm; microphone 1 m away on midpoint. Anechoic chamber; wind supplied via flexible tubes. | Curved, non-monotonic Arnold tongue; coupling weakens with distance, and phase/interference mode varies with propagation delay. Model with delayed radiated field approximately matches far/intermediate distances; authors report deviations under 5 cm and explicitly say near-field behavior needs refinement. See Figs. 1–4 and 6; §5 comparison. | Direct evidence across a controlled distance sweep, but it is the *same class of miniature stopped-pipe apparatus*, not independent confirmation on installed ranks. “1/r far field / 1/r² near field” is a simplified model description, not a validated universal rank-spacing law. |
| Sawicki, “Importance of near- and far-field coupling for the synchronization of organ pipes,” arXiv:2504.00556 (2025), [full text](https://arxiv.org/html/2504.00556v1) | Analytical/averaged and numerical delay-coupled Van der Pol oscillators, with comparison to the earlier miniature-pipe experiment; no new installed-rank experiment. | Proposes \u03ba(\u03c4)=\u03ba_n/\u03c4²+\u03ba_f/\u03c4 and analyzes delay-dependent tongues, phase branches, and bistability; acknowledges discrepancies below 5 cm and refinement needed. | Valuable model analysis, **not a new independent empirical data point**. The near-/far-field decomposition is a modeling hypothesis fitted against prior data; avoid citing it as measured full-scale distance dependence. |
| Fischer et al., “Navier–Stokes meets Synchronization” (2016 talk/slides) | CFD on two coupled pipes, compared with laboratory data. | Reported phase differences around 29–36° at zero crossings in simulations, qualitatively consistent with a model. | Supports feasibility of fluid-dynamic mechanism analysis, not full-rank field validation. |
| Nolle & Finch, “Speech sounds of the flue organ pipe,” *JASA* 91 (1992), 2190–2202, cited in reports 07/32 | Controlled pipe pressure-ramp/speech experiments. | Attack precursor and upper-mode behavior depends on pressure rise time (reported critical range 1–10 periods). | Establishes pipe-startup sensitivity and offers a plausible route for a neighbour to influence attack if it changes the acoustic boundary condition. It is not a pipe-pair/rank synchronization measurement. |
| Carlsson, *On Dynamic Behaviour of Wind Systems for Pipe Organs*, Chalmers doctoral thesis (2002), [catalog record](https://research.chalmers.se/en/publication/579) | Full-scale laboratory wind-system rig and measurements/simulations related to the Örgryte reconstructed Baroque organ; changes to trunk/layout and player fingering. | Abstract states trunk length strongly influences pallet-box pressure; tone-channel transient pressure can be influenced by sensitive attack/release fingering; simulations and rig measurements agree qualitatively. | Full-scale relevance for **pneumatic transients**, not acoustic phase locking. Thesis catalog page is accessible, but full thesis content was not available through the attempted fetch; page/figure-level numerical claims cannot be independently audited here. |

### Experimental detail: what the figures actually show

* **2006 Fig. 6:** frequency-difference plateau and fundamental amplitude trough around zero detuning. The inference of antiphase rests on measured far-field amplitude and a two-source approximation; it does not directly image jet phase. The paper does include the caveat that monopole approximation worsens for higher harmonics.
* **2006 Figs. 7–8:** spectral peaks collapse near the synchronized state; second-harmonic behavior differs from fundamental, as expected if oscillator phase locks and harmonic phases are slaved.
* **2006 Figs. 9–10:** the distance sweep is particularly important for avoiding overclaim. The system progresses from two lines to a broad hump/intermittency to a sharp locked line. This is not merely “more distance means a smoothly narrower lock interval”; local dynamics and noise matter, and the hump's cause remained unresolved.
* **2013 Fig. 4:** measured tongue has strong curvature. The plotted horizontal precision is limited by frequency resolution. Model agreement is strongest away from the near field, and the paper itself calls the <5 cm mismatch significant.

The two prominent experimental publications are therefore related evidence from a focused research programme with similar apparatus and authors, not a broad replication campaign across independent organs, builders, pipe materials, voicings, and windchest types.

## Does the apparatus represent real pipes and ranks?

### Important similarities

* Both lab and organ flue pipes are wind-driven, nonlinear jet/resonator oscillators. Frequency locking as a generic weak-coupling phenomenon is physically plausible across size scales.
* The 2006 paper used a wind belt and organ-like supply, not merely two loudspeakers. It deliberately held supply loading approximately constant when measuring the uncoupled reference.
* The 2013 study varied distance and detuning over a useful parameter grid, and its delayed acoustic model captured several qualitative trends.
* Builder practice reports (Rayleigh's observations, Schuke statements cited in the papers, and organ arrangement conventions) are consistent with some interaction being operationally relevant.

### Scale-up differences that could change coupling by orders of magnitude

1. **Pipe size, scale, and mouth geometry.** The 2006 experiment's 37 × 48 mm stopped pipe and 7 mm cut-up is not a representative sample of every rank. Mouth width, flue, cut-up, nicking, languid, wall geometry, and pipe scale set source strength, phase response, resonator Q, and susceptibility to incoming sound. A “same frequency” comparison does not normalize these.
2. **Distance definition and real spacing.** Lab distance is explicitly between outer walls, with adjustable neighbouring pipes. Actual inter-mouth distances and orientations vary by rank, chest layout, tiering, and facade. Tone-channel sharing puts feet together pneumatically but does not necessarily put mouths at the 1–50 mm separations where the miniature study saw its strongest effect. Real mouth-to-mouth spacing may be larger; wavelengths are also frequency-dependent.
3. **Acoustic environment.** Anechoic measurements isolate direct coupling and make phase/intensity patterns interpretable. An installed organ has reflections, reverberation, case cavities, swell boxes, facade diffraction, and many simultaneous radiators. Reflections can strengthen, weaken, or phase-shift the field at a neighbouring mouth; they can also create room-mediated coupling absent from the simple pair model. Room sound at a pipe mouth is not equivalent to free-field \(1/r\).
4. **Wind boundary condition.** The 2006 pipes were fed from a common wind belt by flexible tubes, and pressure was stable by measurement; this helps isolate acoustic interaction but differs from pallet box, channel, trunk, regulator, and multi-stop loading. Real shared wind may add pitch/frequency shifts or mask an acoustic lock.
5. **Flow regime.** The 2006 report gives Reynolds number around 435 for its setup (the 2013 paper similarly describes miniature pipes); ordinary full-scale mouth jets can have different scales and turbulence. Similar oscillator equations do not guarantee similar coupling coefficients or lock widths.
6. **Operating state.** The pair studies use sustained tones and long FFT windows (2006 used 10 s records, 0.1 Hz nominal resolution). Musical notes often last less than the settling time, and note-on transients, key repetition, tremulant, and chord-dependent pressure dominate. Steady-state locking may not become established before release.
7. **Rank context.** A real rank has pipe-to-pipe tuning scatter, pitch-dependent dimensions, different neighbours, and a designed spatial layout. Pair locking cannot establish collective behavior in mixtures, chorus ranks, or dense clusters. A many-pipe graph can frustrate pairwise phase states.
8. **Source measurement.** A microphone between sources observes the sum. It can reveal spectral peaks and interference but does not directly record each pipe's phase/frequency independently. Wedge-silencing while retaining air use is a clever control, but it changes acoustic loading at the silenced pipe's mouth.

### Geometric scales and caution

At 170 Hz, wavelength is about 2.0 m; at 720 Hz, about 0.48 m. A 10–50 mm gap is acoustically small relative to either wavelength, while 400 mm is substantial for the 720 Hz pair. Real organ pipes can be close at their feet but spread or vertically staggered at mouths. Thus “pipes share a tone channel” and “pipes have strong radiated coupling” are not interchangeable. The first is topological/pneumatic; the second depends on mouth geometry, acoustic field, phase delay, and susceptibility.

The 2013 paper's microphone is 1 m away and described as satisfying its far-field condition for the pair. This is a measurement geometry, not evidence that the interaction *between* the pipes is uniformly far-field at all tested separations.

## Radiated acoustic vs pneumatic coupling

### Acoustic path: strongest direct causal evidence, narrow scope

The loudspeaker control in Abel et al. shows sound alone can entrain the lab pipe. The mutual pipe experiment adds direct evidence of coupled frequency plateaus, phase-sensitive SPL, and distance dependence. This supports acoustic radiation as a sufficient mechanism. In the 2006 discussion, the authors are explicit: the mouth pressure field is sufficient to cause synchronization, but the wind field of a neighbouring pipe may also disturb or “blow away” the adjacent vortex; their experiment cannot decide its contribution. The relative importance of acoustic vs aerodynamic near-field coupling is left for flow visualization and future work.

Do not convert the lab's amplitude trough directly into a generic organ output dip. It is a centerline far-field measurement; another listening position can experience a different interference result. Nor does a trough prove the pipes stopped oscillating: authors argue the pipes continue oscillating but radiate in opposing phase.

### Pneumatic path: strong evidence of pressure interaction, different endpoint

Report 07 cites Pykett's slider-chest measurements and Carlsson's full-scale wind-system thesis for shared-channel and pallet-box effects. Report 08 summarizes that changes in shared wind can shift pipe pitch and amplitude; in the 2006 experiment, turning off one pipe would have changed the other's wind loading, hence the absorber wedge control. This is meaningful evidence that pneumatic interaction can confound acoustic experiments.

But a pressure-induced pitch drift is not phase locking. Pressure variation can make one pipe sharpen/flatten while preserving separate oscillators; a common wind modulation may even move both frequencies together without reducing their relative phase drift. A model/test must measure pressure and each oscillator separately to distinguish these.

### Coupling mechanism: open question, not settled by oscillator fit

The 2013 model factors emission, propagation, and input to the jet using empirical coefficients, and fits observed tongue shape. It expressly calls this coarse-grained, uses the microphone signal as oscillator state with phase correction, and says a complete description needs aeroacoustics. The 2006 authors similarly state that two-oscillator theory captures the scenario but does not capture the extended system's aeroacoustics. Sawicki 2025 improves delayed model analysis but adds no full-scale measurements. Therefore: phase-oscillator DSP may be a useful phenomenological model, but the papers do not justify interpreting its coefficients as a universal organ-build parameter.

## Detuning, lock width, and what numbers can safely be quoted

| Number often repeated | Provenance | Safe wording |
|---|---|---|
| “Lock range is 0.5–4 Hz / 2–15 cents” | Reports 08/32 summarize experimental/model ranges; primary 2006 examples include a 0.7 Hz detuning distance sweep and a loudspeaker plateau −0.3 to +1.1 Hz. | **Not a universal measured range.** Quote the apparatus and frequency. A hertz is not a fixed cent amount: 1 Hz is ~10.2 cents at 170 Hz but ~2.4 cents at 720 Hz. |
| “At 10 mm the pipes lock; at 25 mm they beat” | 2006 stopped miniature pair, 0.7 Hz detuning; 15 mm intermittent. | Valid only for that tested configuration and detuning. Do not infer a 10–25 mm threshold for another rank. |
| “There is a 1 Hz-wide synchronization zone” | 2006 Fig. 9 broad hump has ~1 Hz half-width in a fixed-detuning distance sweep. | Incorrect if called lock width. The authors distinguish hump broadening from the single narrow locked line and cannot identify its cause. |
| “Coupling decays as 1/r near and 1/r² far” | The physical asymptotics and 2013/2025 models are frequently compressed or reversed in summaries. | State precisely: the 2013 model uses radiated far-field pressure \(\sim1/r\); near-field terms have different scaling/phase and its fit deviates at <5 cm. The 2025 paper parameterizes near/far contributions as inverse powers of delay. Neither establishes one universal law for actual rank mouths. |
| “At zero detuning the fundamental cancels and octave is enhanced” | Direct lab pair microphone results and a monopole/phase model; strong in the chosen geometry. | In that pair, harmonic phases showed the expected pattern qualitatively; higher harmonics departed from monopole predictions. Level at the listener depends on position and source directivity. |
| “Synchronization always improves tuning / ensemble blend” | Model-level and builder-level interpretation. | Not established. Locking can stabilize frequency but can reduce radiated level via destructive interference. Phase state can be distance- and delay-dependent. |

For scale only, report 32's statements of routine organ tuning scatter, celeste beat targets, and rank deviations are not coupling-width measurements. A 2–3 Hz celeste beat can lie outside the measured miniature pair's example tongue, but there is no universal rule that a real celeste “would lock” or “cannot lock.” It depends on rank spacing, mouth coupling, tuning, pipe design, and wind. A celeste's intended beat is a powerful negative-control target for any DSP: interaction must not erase deliberate beats by default.

## Octaves, mixtures, celestes, and other ratios

### Unison: experimentally supported, with caveats

The pair experiments are near-unison experiments. They establish locking and anti-/in-phase behaviors at the fundamental. Their results are most directly relevant to neighbouring, near-equal-frequency pipes—not to all stops sounding at one key.

### Octave and higher integer ratios

Reports 07/08 infer possible cross-pipe octave entrainment from a pipe's second resonance and cite a 2019 miniature khaen/free-reed octave result (251.95/503.91 Hz; beats at 0.4 kPa merged at 0.9 kPa). That is evidence in a related free-reed instrument, **not** a full-scale flue-rank octave experiment. Fletcher's mode-locking result is about modes within a nonlinear oscillator and cannot alone prove inter-pipe entrainment. A fundamental plus second harmonic overlap does not guarantee two different pipes will phase-lock: the receiving pipe's phase response, amplitude, detuning, and source field matter.

For mixtures, ratios are not simply “integer means coupled.” A pipe's partial can drive a neighbour whose fundamental is near that partial, but empirical lock widths and stability for 2:1, 3:2, 3:1, and mixture-specific pipe geometries have not been measured in installed ranks in the sources examined. Equal-tempered fifths and thirds create systematic offsets; those offsets can be large compared with any unknown higher-ratio lock range. Avoid hard-coded octave/fifth synchronization until pair tests exist.

### Celestes: contradictory expectations, no direct validation

Three claims coexist:

* Builders and VPO makers intentionally retain detuned ranks to create beats.
* The close, nearly-unison lab pair can lock and lose obvious beating.
* Report 08's suggestion that a close same-chest celeste might lock is explicitly marked as inference, not measured evidence.

The conclusion cannot be “celestes must be exempt” or “celestes should naturally synchronize.” The relevant physical layout may deliberately space, angle, or voice the ranks to preserve beating, or actual acoustic coupling may be weak at their mouth positions. This is an ideal experimental/DSP falsification case: deliberately detuned celeste pairs should retain a stable target beat rate unless measured physical coupling demonstrably pulls them.

## Contradictions, nulls, and limitations in the current claim set

1. **“Real organs synchronize” vs “all direct experiments miniature.”** The literature and builder tradition motivate the effect, but the quantitative synchronization evidence found here uses miniature pairs. No published full-rank controlled detuning/distance sweep was located in the supplied sources or targeted open-source trail.
2. **“Locking reduces beating after a second” vs measurement timescale.** The 2006 papers use 10-second spectra; they demonstrate sustained locked/near-lock regimes, not a universal 0.5–1 s exponential convergence law for every musical attack. Sonus Paradisi's “dynamic pipe coupling” is a producer's phenomenological implementation/report, not a peer-reviewed cross-organ survey. A transient attack can be much shorter than the phase-lock settling time.
3. **“Wind-channel coupling synchronizes” conflates endpoints.** Pressure shifts can pull pitches, but published wind-system measurements do not show an Adler plateau or fixed phase relation for actual rank pipes. Keep pneumatic interaction and acoustic entrainment as separately testable hypotheses.
4. **“The 1 Hz hump is lock width.”** The primary authors explicitly distinguish broadening/intermittency from full locking and list several possible causes; they cannot discriminate them.
5. **“Perfect antiphase cancellation.”** The primary measurement is at a particular point; pipes are not ideal monopoles, and higher-harmonic predictions deviate. Cancellation at one microphone is not global silence.
6. **“Near-field 1/r²” as settled law.** The 2013 paper says near-field propagation becomes angle-dependent and its simple model deviates; 2025 adds a parameterized term but is theoretical. This is not an empirical universal exponent.
7. **“Octave and mixture locking are established.”** The supplied notes overgeneralize from intra-pipe mode locking and a khaen free-reed pair. Cross-pipe flue-octave and mixture locking remains an evidence gap.
8. **Null evidence is scarce.** I found no systematically reported non-locking survey across full-size pairs, no adequately powered field null study, and no measurements proving that typical installed-rank coupling is below audibility. Thus null is “not known,” not “ruled out.”
9. **Research overlap.** The core 2006 and 2013 investigations share Potsdam/Schuke research context and authors; later 2016 and 2018 works are related, not independent replications across separate organ-building laboratories.
10. **Frequency resolution and stationarity.** 10 s FFT gives 0.1 Hz bins, but wind and jet fluctuate. Close to lock boundaries, peak picking and the broad hump can make an exact threshold ambiguous. The 2013 paper's 0.5 Hz detuning steps are coarse relative to sub-Hz tongue widths.

## Audit of supplied research claims

### Research 07 — windchests/actions

* **Keep, with source caveat:** the distinction between shared note-channel and individual-valve chests is relevant to pneumatic coupling topology. Shared tone channels support common pressure transients; that is not the same as radiated phase locking.
* **Keep, narrow:** Woolley pressure ripple and Pykett/Carlsson wind work support dynamic wind and pressure-channel effects. They do not alone quantify mutual acoustic locking or demonstrate that pressure ripple “locks” ranks.
* **Downgrade:** “shared channel … backward acoustic pressure coupling … producing synchronization” should be phrased as plausible/observed in small setups, not established across chest architectures.
* **Downgrade:** Nolle & Finch's externally imposed pressure/acoustic excitation supports precursor suppression under controlled conditions, not the claim that adding a strong 8′ principal universally cleans up/synchronizes upperwork in an installed slider chest.
* **Remove or label conjecture:** “~100–250 scalar ODEs per division” is an engineering estimate; “generational leap” and broad VPO capability comparisons are not evidence for physical extrapolation.
* **Check cited values:** 07's detailed pipe-pressure, pitch-sensitivity, and release claims are not re-verified in this deep dive; this document should not be treated as independently auditing those sources.

### Research 08 — pipe interaction

* **Supported:** pair-level acoustic locking; Adler plateau concept; distance/delay dependence; near-zero detuning antiphase fundamental at the measurement point; intermittent regime observed in miniature apparatus.
* **Overstated:** “strongest acoustic and wind coupling for exactly the unison/octave/mutation combinations” is an inference from shared channels and geometry, not direct measurements of rank interactions.
* **Overstated:** “octave and low-integer-ratio pairs can lock too” is established for the cited khaen octave experiment and theory, not for full-scale flue organ ranks. Explicitly label cross-pipe octave/mutation extensions hypothetical pending tests.
* **Overstated:** “real pipes can pull each other over first 0.5–1.0 s” rests largely on producer observation/heuristic and should not be represented as a universal physical time constant.
* **Overstated:** “outside lock, relative phase should random-walk” is not implied by deterministic coupled oscillators; absent noise it drifts/slips at a structured rate. A random walk needs a noise model and evidence.
* **Overstated:** “inside lock, phase fixed and fundamental reduced” is spatially contingent; the oscillator phase relation may be fixed while recorded levels depend on microphone position, directivity, and harmonic radiation.
* **Unverified:** the stated \(1/r\) far-field and \(1/r^2\) near-field strength rules should not be used as a calibrated production law, especially at <5 cm.
* **Unsupported model leap:** block-rate phase updates and playhead offsets may implement a controllable effect, but no cited measurement validates sampled-wave phase as the source-jet phase or the chosen coefficients for recorded ranks.

### Research 32 — natural variation

* The core pair synchronization summary should inherit the above scale qualification. Its “typically 0.5–4 Hz / 2–15 cents at 1–10 cm” is not a general real-organ empirical distribution.
* “Attack-to-sustain pulling over 50–300 ms” and “real pipes pull closer over attack” are not quantified by the pair experiments as a broad rank result; make it a hypothesis.
* The phrase “anti-phase destructive radiation—actually weakening total acoustic output” needs location qualification; the published pair microphone geometry measures field interference, not integrated radiated power.
* Mixture and celeste statements are useful hypotheses/targets, not direct evidence of lock behavior in those registrations.
* Report 32 has many precise quantitative claims outside this topic whose citations have not been re-audited here; this audit is limited to coupling/extrapolation claims.

## Citation trail: forward and backward links

### Backward citations visible in Abel et al. (2006)

The paper's introduction traces the phenomenon to Rayleigh, Bouasse, organ-builder observations, and earlier single-pipe/flue aeroacoustics. It names Stanzial, Bonsi & Gonzales (ISMA 2001) for earlier detuning measurements and oscillator modeling; Angster, Angster & Miklós (AES 1993) for heuristic pipe coupling; and Rayleigh's *Theory of Sound*. The present report did not obtain full texts for the AES preprint or ISMA 2001 paper, so their apparatus and quantitative claims remain unaudited. Do not count them as independent numerical confirmations without reading them.

### Forward and related citations visible in the provided source list

* Fischer, Bergweiler & Abel (2013), “The Arnold-Tongue…” is available in full HTML and extends the distance/detuning mapping with a delayed acoustic model and CFD context.
* Fischer, Bader & Abel (2016), JASA 140(4):2344, DOI 10.1121/1.4964135, is cited as the experimental distance study. PubMed record was listed in report 08; full publisher article was not fetched directly here. The accessible 2013 arXiv manuscript contains the experimental methods/results and is the primary text relied on above.
* Sawicki, Abel & Schöll (2018), EPJ B, arXiv:1708.06571, is a related theory/experimental synthesis; not an independent full-scale replication.
* Sawicki (2025), arXiv:2504.00556, develops delay/near-/far-field oscillator theory; it cites earlier experimental work and does not add a new rank-scale dataset.
* Sawicki (2025), *Synchronisation zweier Labialpfeifen*, arXiv:2504.02896, was listed but not fetched/audited in this pass.
* Fischer's Potsdam thesis, *Nichtlineare Kopplungsmechanismen akustischer Oszillatoren am Beispiel der Synchronisation von Orgelpfeifen* (2014; catalog/frontdoor docId 6958), was blocked by the archive's Anubis page. No evidence was extracted from thesis contents.
* Carlsson (2002) Chalmers thesis catalog record was readable and confirms full-scale wind-system test rig work, but the downloadable thesis was not inspected.
* The 2019 khaen paper is a conference paper on a free-reed instrument, not flue-rank validation.

**Forward-citation gap:** no citation index/browser search was available in this pass, so this is not a comprehensive 2026 forward-citation census. Direct web search returned an error. The file cites accessible arXiv full texts and source records, but the claimed exhaustive international literature search could not be completed. This is a material access gap, not a negative finding.

## Bounded DSP experiments that discriminate mechanisms

These are validation tests, not claims that DSP should necessarily implement locking.

### A. Minimum three-way test: beats vs pulling vs locking

Use two independently tunable oscillator voices with identical recorded loop content and a separate “truth” phase/frequency telemetry channel. Sweep initial detuning from −3 to +3 Hz in 0.1–0.25 Hz steps at fixed amplitudes, then repeat with coupling off, weak, medium, strong. Run at least 10 randomized initial phase seeds per point and 10-second holds after 1-second warm-up.

Measure instantaneous \(f_1(t), f_2(t)\) via analytic-signal phase derivative (not FFT peak alone), unwrapped relative phase \(\Delta\phi(t)\), and output envelope at several virtual listener angles.

* **Linear beating only:** \(f_1,f_2\) remain at uncoupled values; \(\Delta\phi\) ramps linearly; beat rate equals \(|\Delta f|\); envelope modulation is periodic; no \(\Delta f\) plateau.
* **Frequency pulling without locking:** both measured frequencies shift toward each other but remain distinct; phase continues slipping; no zero-difference plateau.
* **Locking:** sustained \(\Delta\phi\) bounded around a fixed point; both instantaneous frequencies converge to common frequency; plateau in observed frequency difference over a nonzero detuning interval; phase slips appear near boundaries; plateau width increases with coupling.
* **Static sample combing artifact:** output level depends strongly on initial phase but telemetry frequencies do not respond and relative phase does not settle dynamically.

Do not infer lock from envelope beating alone.

### B. Avoid a forced “lock” by the measurement itself

Run the above on the dry oscillator outputs *before* room convolution, then after independent spatial propagation. Keep a second monitor on each voice. This separates oscillator phase dynamics from far-field interference. Sweep listener location: a true phase lock persists in telemetry while the level dip changes with location; purely spatial cancellation changes the mix but not oscillator states.

### C. Separate shared wind from acoustic coupling

Implement two independently switchable coupling paths:

* acoustic phase-response coupling \(K_a(d,\Delta f)\);
* common pressure bus \(P(t)\) affecting each voice's frequency/gain according to calibrated sensitivity \(s_i\).

Four conditions: neither, acoustic only, wind only, both. Under wind-only, pressure telemetry should explain correlated pitch shifts; relative phase may still drift. Under acoustic-only, a genuine locking plateau can exist without common pressure modulation. If both reproduce the same apparent pitch convergence, estimate the residual after regressing each pipe's frequency against measured \(P(t)\).

Bound pressure tests to 0–5% common modulation and sensitivities from source-specific calibration; do not infer those numbers from a generic flue value. Make shared-pressure effects slow and channel topology-dependent; avoid globally coupling every note on a division.

### D. Distance / delay / geometry sweep

Use a geometry grid reflecting both lab and plausible rank layouts: mouth separations 2 cm, 5 cm, 10 cm, 20 cm, 40 cm, 80 cm; vary orientation and vertical offset. At 170 Hz and 720 Hz, compute propagation delay from sound speed and actual 3-D separation. Test at least free field and a simple reflective case. Report lock boundary in Hz and cents, with frequency-dependent conversion shown separately.

Required output: tongue plot \(\Delta f_\text{uncoupled}\) vs. separation, separate positive/negative boundaries, phase state, listener SPL, and confidence intervals over initial phase/noise seeds. A monotone \(1/r\) fit must be compared against empirical calibration; do not impose inverse-distance attenuation into near field without evidence.

### E. Test uncertainty and nulls

Predefine the practical null: across a parameter range, no statistically resolved frequency pulling/phase concentration above measurement precision, even if the output envelope beats. Estimate minimum detectable frequency shift (e.g. 0.02 Hz over long synthetic observation; set higher for noisy samples), lock probability by seed, and phase concentration (e.g. circular resultant \(R\)). Report non-locking regions as results. Add white and colored phase noise separately; do not call stochastic phase slips “natural” unless matched to measured data.

### F. Attack-time and short-note bound

Start the receiving pipe while the driver is already sustained. Sweep onset phase, detuning, and attack duration; compare attack spectra and time-to-stable frequency. Test note lengths 50, 100, 200, 500, 1000 ms. If the full lock develops only after the note ends, steady-state coupling should not be applied to that event. Keep transient attack DSP separate from sustain coupling.

### G. Octave/mixture/celeste falsification matrix

For each ratio 1:1, 2:1, 3:2, 3:1 and 5:4, sweep detuning around the ratio in cents and Hz; vary source partial level and receiving pipe's phase-response coefficient. For celeste tests, target independently measured beat rates (e.g. 0.5, 1.5, 3 Hz) and require the model to retain the beat where coupling is below empirically supported thresholds. Report unison evidence separately; do not extrapolate its coefficient to octave or fifth.

### DSP acceptance criteria

No coupling feature should ship as “physical” until it:

1. reproduces distinct uncoupled beats at zero coupling;
2. generates pulling and a measurable lock plateau only when calibrated coupling supports it;
3. keeps phase dynamics distinct from room cancellation;
4. leaves shared-wind modulation independently switchable;
5. preserves celeste and mixture behavior unless measured ratios/geometry justify pulling;
6. includes a zero-coupling control and per-rank calibration path;
7. passes full-scale field recordings/known pipe-pair experiments, not only oscillator simulations.

## What evidence would settle the scale-up question?

An informative field study would select several actual organs with documented chest type and accessible pipe geometry, including at least: one slider chest, one individual-valve chest, a close facade pair, and a deliberately detuned celeste. Record two adjacent pipes separately with miniature microphones/probes or directional near-field microphones while maintaining normal wind, then record their combined field. Vary one pipe's tuning in small measured increments without changing the other's wind load (or use a validated dummy load), and vary spacing/orientation only where feasible. Log pipe-foot pressure, tone-channel pressure, temperature, and microphone positions. Repeat with (i) sound absorption at the neighbour mouth while retaining airflow, (ii) acoustically isolated/distant pipes sharing wind, and (iii) acoustically close pipes on separate wind supplies if feasible.

Report per-pipe instantaneous frequencies, phase slips, wind-pressure spectra, attack response, and far-field SPL at multiple positions. Publish null pairs and raw signals. A single instrument cannot establish a universal law, but this would distinguish acoustic entrainment from wind interaction and test whether miniature thresholds survive realistic geometry.

## Source access and scope gaps

* Web search was unavailable (tool returned an error); the forward-citation chain is incomplete.
* Full texts for Angster et al. AES 1993, Stanzial et al. ISMA 2001, Fischer's 2014 Potsdam thesis, and Sawicki's German 2025 preprint were not reviewed.
* Potsdam repository access was blocked by an anti-bot page. Chalmers thesis catalog abstract was readable, not the full thesis.
* The cited 2016 JASA publisher full text was not fetched directly; 2013 open manuscript and 2006 full text were used.
* No full-scale rank coupling experiment or systematic null survey was located. This does not establish that such work does not exist.
* Page-number citations are given where journal metadata allows; for HTML preprints, section/figure links are more robust than PDF page numbers. 2006: §III.C–D, Figs. 6–10; 2013: experimental setup and Figs. 1–4; 2025: §§3–6, Figs. 1–6.

## References consulted

1. M. Abel, S. Bergweiler, R. Gerhard-Multhaupt, “Synchronization of organ pipes: experimental observations and modeling,” *J. Acoust. Soc. Am.* 119(4), 2467–2475 (2006), DOI [10.1121/1.2170441](https://doi.org/10.1121/1.2170441); [arXiv full text](https://arxiv.org/html/physics/0506094v2).
2. J. Fischer, S. Bergweiler, M. Abel, “The Arnold-Tongue of Coupled Acoustic Oscillators,” [arXiv:1311.5797](https://arxiv.org/html/1311.5797v1) (2013).
3. J. L. Fischer, R. Bader, M. Abel, “Aeroacoustical coupling and synchronization of organ pipes,” *JASA* 140(4), 2344 (2016), DOI [10.1121/1.4964135](https://doi.org/10.1121/1.4964135); [PubMed record](https://pubmed.ncbi.nlm.nih.gov/27794343).
4. J. Sawicki, “Importance of near- and far-field coupling for the synchronization of organ pipes,” [arXiv:2504.00556](https://arxiv.org/html/2504.00556v1) (2025).
5. T. Carlsson, *On Dynamic Behaviour of Wind Systems for Pipe Organs*, Chalmers doctoral thesis (2002), [catalog record](https://research.chalmers.se/en/publication/579).
6. J. Angster, J. Angster, A. Miklós, “Coupling between simultaneously sounded organ pipes,” AES 94th Convention Preprint 3534 (1993), cited in Abel et al.; not directly accessed.
7. D. Stanzial, D. Bonsi, D. Gonzales, “Nonlinear modelling of the mitnahme-effekt in coupled organ pipes,” ISMA 2001, pp. 333–337, cited in Abel et al.; not directly accessed.
8. N. H. Fletcher, “Mode locking in nonlinearly excited inharmonic musical oscillators,” *JASA* 64 (1978), 1566–1569, DOI [10.1121/1.382139](https://doi.org/10.1121/1.382139). Relevant to within-instrument modes; not direct cross-pipe evidence.
9. “The Khaen as a Miniature Pipe Organ,” ISMA 2019, PDF [link](https://pub.dega-akustik.de/ISMA2019/data/articles/000069.pdf); free-reed octave example cited in research note 08; PDF endpoint was unavailable to the fetch tool in this pass.
10. Research notes supplied for this task: [07-windchests-and-actions.md](../07-windchests-and-actions.md), [08-pipe-interaction.md](../08-pipe-interaction.md), [32-natural-variation.md](../32-natural-variation.md).
