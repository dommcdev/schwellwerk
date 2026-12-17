# Enclosure measurements: evidence audit and identification plan

*Research addendum to [`../10-swell-boxes.md`](../10-swell-boxes.md). Focus: unresolved physical measurement questions, primary-source traceability, counterexamples, and an executable protocol. Evidence checked 2026-12-16. This file is the only new/modified deliverable for this task.*

## Executive findings

1. **The often-repeated “160 Hz corner” is not a measured universal box corner.** It is Colin Pykett's fitted descriptor for a smoothed, generic closed/open spectral ratio, not a calibration result on a named instrument. “Corner” here is the −3 dB point relative to the fit's low-frequency plateau; it is not automatically the acoustic crossover of a causal first-order filter. The raw spectra, box identities, mic geometry, shutter angles, and fit residuals are not published alongside the figures. Treat it as a prior, not a design requirement.
2. **The headline 35 dB contrast (30 Hz to 8 kHz) describes a frequency-dependent difference in attenuation**, not “35 dB swell range” at one frequency. It comes from the ordinate range of Pykett's generic curves. The independent measurements summarized by Braasch et al. instead give a maximum range on the order of 10–20 dB near 2 kHz for their tested swell systems. These can coexist: different boxes, frequencies, and metrics. Do not use either as a universal closed-state floor.
3. **There is no defensible published universal shutter travel time, blade angle-area curve, or millimetre-to-pedal calibration.** The 125 ms in Pykett's electronic circuit is a chosen mimic time constant, not a measurement of a real organ. The “one-minute” Willis figure is an extreme operator mode reported secondhand, not a representative full-travel time. “16 stages” describes control resolution, not travel duration.
4. **A single static transfer curve cannot identify chamber acoustics.** The output changes with pipe/rank position, spectrum, shutter orientation, room and microphone direction, and possibly state/history. Box responses should first be reported as *in-situ relative transfer functions* for specified sources/receiver positions; separate source movement, room effects, and operator motion before fitting a model.
5. **Best-supported next step:** measure multiple boxes with synchronized shutter-angle/position and audio, a calibrated repeatable internal source plus actual pipes, fixed multi-position microphones, and repeated ascending/descending trajectories. Publish raw WAV/metadata and a geometry drawing. Fit amplitude, smooth spectral response, directivity, and dynamic hysteresis as separable layers with uncertainty intervals.

## Audit of first-pass numbers in `10-swell-boxes.md`

| First-pass claim | Audit / correction | What is actually supported |
|---|---|---|
| Closed state: ~35 dB difference between 30 Hz and 8 kHz; corner ~160 Hz [10-swell-boxes.md §2.1, refs 4] | Pykett's 2023 article explicitly calls Figure 2/3 curves generic, averaged, and strongly smoothed; the open curve is defined as a flat 0 dB reference. 160 Hz is the fitted −3 dB point of his selected network, and the author says it will not apply to every box. The figure has no raw points, named organs, confidence interval, or full apparatus. | Directional hypothesis: attenuation tends to rise with frequency for the tested wooden boxes. Do not hard-code either number as universal. Source: Pykett, “Swell boxes and swell pedals—Part 1,” section “Swell box frequency response,” Fig. 2 (three positions), Fig. 3 (position family), and conclusions: http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm . Fetched text verified 2026-12-16. |
| 10–20 dB swell range at ~2 kHz [refs 8–9] | Braasch et al. is an independent experimental source, but the supplied article/abstract must be distinguished. The 2004 JASA supplement is a meeting abstract (“door swell” about 10 dB); the 2008 JASA paper reports 10–20 dB max near 2 kHz for tested swell-box device(s). Not an across-organ population range. “Range” is between endpoint settings, not necessarily insertion loss relative to an unboxed pipe. | Cite the specific device, frequency, setting pair, microphone/transfer method and article figure/table before using as a calibration target. DOI: https://doi.org/10.1121/1.2828062 ; PubMed abstract: https://pubmed.ncbi.nlm.nih.gov/18345856 ; 2004 abstract: https://pubs.aip.org/asa/jasa/article/116/4_Supplement/2514/536712/A-comparison-of-different-expression-devices-in . Full 2008 apparatus/figures were not available in this pass. |
| Lars's home, Bureå church, chapel reductions [§2.1, ref 12] | Useful counterexamples to universality, but not metrological transfer functions. The page says full-swell clusters, recordings edited in Audacity, spectrum feature/export and subtraction; no calibrated mic, fixed verified geometry, room correction, SPL calibration, repeatability, raw data uncertainty, or state-angle instrument is specified. Played pipes and room are part of result. | Evidence for substantial between-box/measurement variability and for avoiding a universal curve. It does not establish calibrated absolute attenuation. https://familjenpalo.se/vpo/swellbox-modeling . |
| 15 dB mid-band + 25–30 dB at 8 kHz recommended floor [§5.3] | This is a proposed engineering default, not a literature result. It should be labelled prior and tested; the 10 dB Bureå chapel example is a counterexample to 15 dB mid-band. “Floor” is ambiguous: static attenuation at closed vs lower bound of gain curve vs noise/leakage. | Retain only as an initial tunable prior with an explicit `closed/open relative dB` definition. Better expose measured frequency-dependent closed/open curve and a separate minimum dynamic parameter. |
| 125 ms mechanism time constant [§3.4 and §5.5] | Circuit component choice from Pykett's electronic-organ mimic (4.7 μF etc.), not observational data from a real box. A first-order 125 ms time constant has 10–90% step rise ≈ 275 ms, but actual actuator, blades, foot trajectory and controller jointly determine observed time. | A sensible initial smoothing constant for a prototype only. Never call it a measured shutter full-travel duration. |
| Willis “one-minute full travel” [§3.2] | Pykett disputes patent claims and characterizes the system as selectable discrete speeds; Mander forum recollection says slowest setting is “glacial one-minute full travel.” This is anecdotal/extreme and the operational meaning (pedal command dwell? traverse? one direction?) is not independently instrumented. | Evidence that operator range can be extremely broad, not typical speed. Pykett Part 2 and Willis system article: https://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part2.htm ; https://colinpykett.org.uk/speedandgradation.htm ; forum https://mander-organs-forum.invisionzone.com/topic/799-swell-shutters/ . |
| 1–2 s default full travel [§5.5] | Explicitly first-pass estimate, not sourced. No basis in cited specifications. | Do not publish as typical. Implement adjustable travel/slew and measure actual operator trajectories on examples before selecting defaults. |
| Sample positions k = 0, .05, .1, .2, .4, .7, 1 [§5.7] | Useful oversampling near closure motivated by Pykett's generic plot, but `k` is undefined physically and equal pedal travel is not equal blade angle, free area, or acoustic change. Sparse intermediate samples can miss nonmonotonic combing/directivity and resonances. | Use both equal *measured blade-angle* points and adaptive sampling where spectral curves change rapidly; retain state/time and hysteresis. |
| Fraunhofer ~5 dB / symmetry [§1.1, ref 22] | Applies to a specific traditional vs removable shutter design and stated direction/frequency (2.5 kHz); not a general shutter-orientation correction. | Strong warning to measure directivity and geometry-specific radiation. Primary citation as recorded in note: Angster, Rucz & Miklós, ISMA 2019, paper and figure should be inspected: https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf . |
| 264/253 Hz Schroeder frequencies, diffuse fraction [§2.3, ref 20] | Results from a particular Inspired Acoustics organ/box and chosen rectangular-room model. Schroeder transition does not prove a diffuse field at every point/frequency or validate one FIR per box for all pipe locations. | Treat as a site-specific modelling result. Test spatial coherence and position dependence before collapsing to one box response. https://inspiredacoustics.com/en/inspirations/blog/acoustics-pab-organ/view . |
| “below 100 Hz barely change” [§5.2] | Pykett's curve suggests a trend for the tested aggregate; lower frequencies can still change with wall modes, leakage paths, room modes, and microphone placement. Also low fundamentals may have poor SNR and spectral-resolution bias. | Hypothesis, not invariant. Measure at least 20–500 Hz with long records, calibrated levels, and multiple positions. |

### Key definitional clean-up

Always distinguish these quantities (do not call them all “attenuation”):

- **Relative closed/open transfer**: `20 log10 |P_closed(f)/P_open(f)|` with same source excitation, mic, room and source state. Pykett/Lars-style spectral subtraction approximates this but can be contaminated by source drift and incoherent pipe mixtures.
- **Insertion loss**: comparison to a defined unboxed or alternate-radiation condition. Usually unavailable without physically removing/altering the enclosure.
- **Dynamic range**: difference between two shutter settings at a defined receiver, spectrum, metric and time window.
- **Closed-state leakage**: acoustic energy exiting a nominally closed box; depends on seal, walls, floor/roof, other openings, and paths not just blade gap.
- **Perceived loudness change**: psychoacoustic outcome; not equivalent to broadband SPL or one frequency bin.

## Primary-source trail and what it establishes

### Mechanical design / historical operators

**Abraham Jordan, St Magnus the Martyr (1712).** Pykett Part 2 traces the early design as a single large sliding shutter operated by a foot lever. This is a historical precursor, not a louver-angle analogue. Seek the original patent/period account and surviving organ documentation before claiming exact travel or opening geometry. The title/claim appears in later organ histories; the 2023 Pykett discussion gives a secondary trail, not primary measurements.

**Hope-Jones, individual electro-pneumatic shades and staged switch.** Pykett Part 2 discusses the servo and later one-pneumatic-per-shutter arrangement; Skinner's *The Modern Organ* (1917), chapter “The Swell-Box,” is an early builder's primary description: https://www.craftsmanpipeorgans.com/library/skinner-modern-organ-1917/03-the-swell-box/ . The relevant historical engineering evidence is control architecture and intended speed/smoothness trade-off, not measured angular velocity or acoustics. The first-pass note's “16-stage Skinner” and “twice as fast” should be followed back to the exact *Diapason* issue/page cited by Craftsman; currently a tertiary citation chain.

**Whiffle-tree / ganged pneumatics.** James Tickel's builder article describes individual versus ganged action and their design trade-offs (speed vs smoothness/noise); *Journal of American Organbuilding*, Feb. 2019, “Swell Box Design and Construction,” especially the pages discussing trace, motors, and individual actions: https://www.leekpipeorgans.com/wp-content/uploads/2019/05/Swell-Box-Design-and-Construction.pdf . Web fetch could not extract PDF text; search indexing exposes a passage saying a motor has discrete stages, 16 common. Page-accurate quotation awaits PDF/manual examination.

**Willis Infinite Speed and Gradation.** Patent-derived claim language is not field measurement. Pykett's own comparison is valuable precisely because it distinguishes patent rhetoric from practical selectivity (5 closing and 6 opening speeds, per note [7]); original patent images/specification and Willis installation logs remain unexamined. Verify patent number/date and claim text from Google Patents/Espacenet before treating any stated range as operational.

**Modern motor specifications.** Peterson, OSI, and Heuss/Laukhuff documentation establishes available stage counts, mechanisms, and adjustment capabilities, not necessarily actual shade travel time under load. Heuss product page (former Laukhuff VII): https://www.ottoheuss.de/en/Swell-engine-VII/3010500 . Record the load, number/mass of shades, linkage leverage, supply voltage/wind pressure, and endpoints for any speed inference. “8/16 stages” is quantization, not a dynamic response constant.

### French/German builders and nomenclature: primary evidence, not acoustic data

- **Schwellkasten / Schwellwerk / Jalousieschweller / Schwellbretter / Lamellen** and **boîte expressive / jalousies / volets / pédale d'expression** identify the same broad function, but not one construction. Searches under the broader terms mostly return lexicons and organ descriptions, not instrumented acoustics. Cross-language searches need design-specific terms (e.g. *Schwelljalousien*, *Jalousieöffnung*, *Schwelltritt*, *ouverture des volets*, *angle des jalousies*, *mesure acoustique boîte expressive*).
- **Eule, St. Nikolaus Brauweiler** gives unusually specific builder documentation: 5 cm solid-wood box; vertical slats on front and both narrow sides; a second pedal independently opens shutters facing the exterior wall, intentionally producing a more indirect/damped distant effect; internal tuning passage. https://www.euleorgelbau.de/brauweiler-eule-orgel . This is direct evidence that “one front shutter set / one scalar enclosure” misses chambers with independently controlled radiating faces. No measured angles, spectra, or travel times are supplied.
- **Eule, Belgorod Philharmonic** reports 5 cm solid wood and vertical wooden shutters. https://www.euleorgelbau.de/de/orgeln/arbeiten/belgorod-philharmonie . Builder's construction description, not acoustic measurement.
- **Münsterschwarzach** description confirms foot-operated wooden *Schwelljalousien/Schwellbretter* but supplies no physical data: https://www.abtei-muensterschwarzach.de/kloster/kirche/orgelprojekt/das-schwellwerk-der-orgel .
- **French thesis, “La boîte expressive de l'orgue : étude acoustique de la densité de tuyaux et d'une façade à ouverture variable” (2022)** is directly relevant to variable facade aperture, but HAL served an Anubis challenge during this pass. Metadata/document: https://hal.science/hal-03838112v1/document ; likely corresponding record https://hal.science/hal-03838112 . First-pass note reports a 2 cm slatted model box (~134×98×58 cm) and a slit response rising ~20 dB/decade up to ~2.7 kHz; these are **small-model facade/slot** findings and must not be silently generalized to a historic full swell box. Obtain the PDF through a normal browser/institutional repository, then extract thesis chapter, apparatus, figures, and uncertainty.
- **HAL doctoral thesis, “Acoustic radiation of great organs: investigation of the effect of the buffet and the swell box.”** Relevant whole-instrument/chamber context; repository access blocked by Anubis in this pass: https://theses.hal.science/tel-04346567 . First-pass summary says dynamic crescendo/decrescendo changes outside more than inside and SPL metrics predict perception poorly. Need original figures and methods to determine sensor locations and whether values are reproducible.
- **Ruffatti Hyperdynamic Expression Box** is a builder's primary account of a design intervention: closed shutters create increased internal reflections/pressure and force more sound through walls; internal treatment is proposed to control that effect. https://ruffatti.com/en/research/the-hyperdynamic-expression-box/ . No independently replicated quantitative measurements were found. Treat as testable chamber-interaction hypothesis, not established universal law.
- **Schoenstein Double Expression System** builder account says shades should open nearly 90°, close tightly, and double nested boxes create a sound trap. https://schoenstein.com/sound . “Nearly 90°” is a design target for that system, not evidence that typical organ shutters traverse 90°. Nested box counterexample shows one-box attenuation floor cannot describe all architectures.

### Acoustic measurements / counterexamples

- Pykett Part 1 is the clearest openly readable measured-response account found, but genericized and not accompanied by raw files or full apparatus (above).
- Lars reports three sharply differing spectral patterns, including non-monotonic high-frequency differences and a funeral-chapel box with much smaller attenuation. This is the clearest counterexample to prescribing a standard curve; methods are exploratory, not calibrated.
- Braasch et al. is the peer-reviewed measurement trail for expression devices. The abstracted 10–20 dB figure near 2 kHz is not enough to reconstruct which transfer function, receiver, box design, or averaging generated it. Full article access is a priority.
- **Meyer & Wayne, “Attenuation of Pipe-Organ Tone by Swell Shutters,” JASA 33(11) Suppl. (1961)** is an early primary measurement citation: https://pubs.aip.org/asa/jasa/article/33/11_Supplement/1652/740797/Attenuation-of-Pipe-Organ-Tone-by-Swell-Shutters . Available abstract says average response has a uniform negative slope; no numeric values in abstract. Need scan/meeting program/full proceedings to identify source, shutter positions, frequencies, and whether “uniform slope” means across frequency or position.
- **DAGA 2004, “Expression Devices in Pipe Organs,” Strasbourg** used cross-correlation/transfer-function methods with loudspeaker inside and dummy head outside, several door settings (per first-pass note). PDF: http://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf . Download unavailable through current text fetch. Inspect figures and protocol; loudspeaker excitation offers repeatability but differs from a live pipe array's distributed directional sources.
- **Fraunhofer IBP**: Angster et al., “25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart,” ISMA 2019, includes comparison of conventional and innovative removable shutters; reported asymmetry/symmetry and direction-dependent 2.5 kHz results. https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf . Need establish whether response is normalized per shutter opening, what 0° axis means, and how mic/source are positioned. Specific test, not general rule.
- **SAAT 2023 directivity**: Villegas Curulla et al., “Directivity of a small pipe organ buffet,” DOI https://doi.org/10.58874/saat.2022.205 . Shows cavity dominance at low bands and frontal/lateral differences at high bands for a small positive buffet. Not a swell-box open/closed attenuation test; reinforces receiver-angle dependence.

## Mechanism and geometry: what can and cannot be inferred

### Blade angle is not free area

For ideal flat parallel louvers with blade chord `c`, pitch `p`, and rotation angle `θ`, projected open fraction is approximately a clipped function of `p − c cos(θ)` (exact sign/zero depends on angle convention and overlap), divided by pitch; the true *acoustic* aperture differs due to overlap, frame, edge seals, blade thickness, diffraction, and side/top leakage. Without `c`, `p`, pivot offsets and actual angle, a “90° open” label says little about acoustic free area. For a real shutter bank, measure each blade angle and projected clear area from calibrated images/CAD; do not infer effective area from pedal MIDI.

Even exact geometrical area does not yield attenuation linearly: acoustic radiation impedance, aperture wavelength ratio, internal standing waves, direct line-of-sight from pipe mouths, and cavity mode density all matter. A simple aperture law may predict a trend, not a universal dB curve. Specifically, when aperture dimension is small vs wavelength, radiation efficiency is strongly frequency dependent; when dimensions approach wavelength, directionality and interference become important. A single scalar `area(θ)` cannot reproduce these effects.

### Travel, velocity and hysteresis

The actuator chain is pedal → electrical/pneumatic/mechanical command → motor/servo → trace/linkage → blade rotation. It may include backlash, deadband, switch stages, motor acceleration, damping, pressure dependence, friction, gravity, blade collisions, and unequal loads. Consequently there are at least three separate curves:

1. **Static command map:** pedal coordinate `u` → blade angle(s) `θ_i` after settling; record opening vs closing.
2. **Dynamic transfer:** command trajectory → `θ_i(t)`; record onset delay, full/partial travel times, velocity, overshoot, and settling.
3. **Acoustic response:** `θ_i` and trajectory/history → pressure/spectrum at receiver `H(f, r, φ, state, history)`.

A 16-step motor may update angular position in steps but the organist's foot moves continuously and the blades/mass can smooth the mechanical response; conversely individually actuated blades can create audible/stair-step spectral changes. The number of control steps alone does not settle this. Modern staged controllers and historic mechanical pedals are counterexamples to one universal dynamic model.

### Chamber / multiple-stop interaction

For a linear, time-invariant room-box in the small-signal regime, acoustic pressures from independent pipe sources superpose. But *measured ratios* do not necessarily: coherent pipe partials interfere; pipe directivity/source position differs; neighboring pipes alter scattering; shutters and walls couple through cavity modes; source output and pitch can drift with wind pressure. Dynamic/level-dependent effects (wind pressure, panel vibration, moving shutters, pneumatic power supply) add nonlinearity. A shared box therefore does not imply the same transfer for every rank. Equally, an isolated rank curve cannot simply be summed as dB; sum complex pressure or power according to coherence.

Test interaction explicitly with three excitation states at the same shutters: (a) calibrated loudspeaker(s), (b) each pipe/rank separately where feasible, (c) representative multi-rank combinations. Compare normalized complex transfer where phase/coherence is measurable and magnitude statistics otherwise. Include silence/noise floor. Keep pipe wind supply stable and log pressure.

## Reproducible identification protocol (proposed)

### A. Site and apparatus record

For every box publish a stable ID, organ/build year/builder, enclosure dimensions (inside width/depth/height), wall/floor/roof material and thickness, internal lining/absorber, openings and seals, shutter count, each blade width/thickness/pitch/pivot, orientation, edge overlap/seal, linkage type, actuator/controller model, stage count, supply (voltage/pressure), stop inventory and pipe positions. Include orthogonal photos with scales and a plan/elevation drawing. Mark every receiver/source in coordinates relative to a surveyed origin. Record ambient temperature/humidity and room occupancy/door state.

### B. State sensing and repeatability

- Fit non-invasive optical fiducials to at least one blade at each end and one central blade; use calibrated video or rotary encoders. Validate that blades do not twist or lag nonuniformly. Log pedal displacement (or MIDI CC plus physical sensor) and actuator voltage/pressure synchronously.
- Measure actual closed/open mechanical endpoints and every blade angle; define normalized *angle* `kθ`, normalized pedal `ku`, and projected clear area `Aproj/Amax` separately. Report all three, never one unnamed `k`.
- Run at least 10 opening and 10 closing sweeps at slow, medium and fast pedal trajectories; include step commands and reversals/dwell at 0, 5, 10, 20, 40, 70, 100% of travel. Repeat after power cycle and at representative actuator supply/load. Quantify deadband, hysteresis width, per-blade skew, velocity, delay and full-travel time distributions (median, 5–95% interval).
- Fit the quasi-static mapping with monotone splines only if data support monotonicity; retain opening and closing branches separately where hysteresis exceeds measurement uncertainty. Report command-to-angle and angle-to-area distinctly.

### C. Acoustic apparatus and source choices

Use two complementary excitations, not one:

1. **Repeatable electrical source:** calibrated full-range dodecahedral/small loudspeaker or a set of known broadband sources placed at documented pipe-array positions. Use logarithmic sweep or periodic multisine; measure source reference with an internal reference mic. Check source directivity and distortion. Multiple placements approximate distributed ranks; one loudspeaker at the center is not a pipe array.
2. **Real organ source:** sustained notes/chords at fixed registration and wind state, with MIDI/performance capture; repeat each condition. Use at least one low fundamental-rich rank, one bright/flue rank, one reed (if available), and multi-rank combinations. Stabilize pitch, temperature and wind; measure a windchest/manometer reference. Use repeated takes and normalize to an internal reference or monitor pipe signal, not only nominal MIDI velocity.

Calibrated class 1 microphones or measurement microphones, fixed stands, preamp gain locked, 24-bit/48 kHz or higher (96 kHz if high harmonics are a target). Calibrate before/after with an acoustic calibrator. Record one or more microphones **inside** and a grid outside: frontal axis, lateral sides, above/below where practical, at near-field and audience positions. Record room impulse response and background noise. Preserve raw audio; avoid automatic gain, compression, denoise, and independent normalization.

### D. Shutter-state plan

At minimum take 15 static states using *measured angle* spanning the range, plus dense points near closure (e.g. 0, 1, 2, 5, 10, 15, 20, 30, 40, 55, 70, 85, 100% of angle). This is an initial grid, not a presumed universal response. Add states adaptively wherever adjacent transfer curves differ >1 dB in a third-octave band or exhibit local spectral features. At every state wait for mechanical settling and capture ≥3 repeats. Randomize state order across repetitions to reduce drift; also run monotone sweeps to characterize history. Full closed/open endpoints must be mechanically verified, not pedal endpoint assumptions.

### E. Analysis and reporting

For swept source, estimate impulse responses and transfer function `H(f, r, θ)` using the source reference. Report complex and magnitude response, coherence, noise floor, averaging/window/time gate, frequency resolution, smoothing (prefer 1/12-octave and unsmoothed raw), calibration uncertainty, and repeat variance. For pipes, report per-note harmonics and band-limited level with fundamental, rank, note, wind, and mic geometry; avoid dividing unrelated chord spectra if phase/source drift is material.

Primary response: `ΔL(f,r,θ)=20log10(|H(f,r,θ)|/|H(f,r,θ_open)|)`. Publish band curves and selected frequencies (31.5, 63, 125, 250, 500 Hz, 1, 2, 4, 8 kHz) with 95% intervals. Also publish broadband `LAeq`, `LCeq`, unweighted level, and loudness model only as secondary metrics. Do not equate a 2 kHz octave result to broadband range.

Separate:
- **Direct-path/early response** using a documented time gate where room permits;
- **total room response** for actual listener experience;
- **inside response** and outside response, to test claims of closed-state pressure changes;
- **directionality** at matched radii/angles (spherical-ish grid or at least front/sides/rear);
- **position/rank response** across multiple source locations;
- **static vs dynamic** trajectories, including open-close loops and reversals.

Fit competing low-complexity models on training states, test on held-out states/locations: (i) scalar gain; (ii) first-order low-pass/shelf; (iii) frequency-dependent smooth spline; (iv) per-source-position response; (v) angle/area-parametric model with chamber/directivity terms. Report residuals and cross-validation. A model is not supported because it looks plausible; it should predict unseen shutter states and receiver positions within declared error (e.g. 2 dB median over bands, a provisional engineering criterion).

### F. Auditory validation

Level-match open-state references; blind/randomize paired trajectories. Include both steady states and musical excerpts with sustained chords and moving lines, randomized organist foot trajectories recorded from real performers. Ask separate questions: perceived loudness, brightness, distance, “suppressed power,” and controllability. SPL-only scoring misses listener/task effects, as the TEL work reportedly found. Test with multiple listeners and rooms; publish stimuli and the mapping from pedal to measured blade state.

## Identification questions, ranked by expected design impact

1. **Between-box response variation:** Does a low-order rank-independent filter predict held-out pipes/positions within ~2 dB, or must each rank/position differ? Run three box geometries, including a chamber with side shutters and at least one very tight/high-range design.
2. **Angle/area response and near-closed sensitivity:** Is Pykett's early jump caused by non-linear area, leakage path closure, high-frequency line-of-sight, or spectral measurement/source distribution? Simultaneously measure angles, aperture imaging, impulse responses, internal/external field.
3. **Frequency floor vs material/leakage:** Determine whether bass carry-through correlates with panel vibration, gaps, wall/floor transmission, or cavity modes. Use accelerometers/laser vibrometry on panels plus inside/outside mics; temporarily seal specific gaps only with builder permission and document reversible interventions.
4. **Dynamic operator response:** Measure real pedal and blade trajectories on mechanical direct trace, pneumatic staged, and modern servo examples. Quantify full travel and small-signal bandwidth; distinguish motor command from physical blade response and acoustic response.
5. **Hysteresis / direction:** Compare opening and closing at same measured blade angle and after different dwell/approach states. Check backlash and any wind/temperature/speed dependencies.
6. **Spatial chamber interaction:** Map pressure inside and around the box; examine front/side/top radiation and the effect of independently operated shutter faces. Eule Brauweiler is a concrete candidate for front vs exterior-side shutter trials.
7. **Shared-stop interaction:** Establish whether normalized response is stable with one rank vs full division, including coherent/unison couplers and wind pressure changes.
8. **Perceptual predictors:** Compare spectra, loudness models and directivity against listeners' judgements of controllability and musical expression.

## Access gaps / work not completed

- HAL record/document for the French 2022 thesis and TEL doctoral thesis returned an Anubis bot-challenge page; no original PDF pages/figures could be verified here.
- PDF text extraction failed for Tickel's AIO/Journ. American Organbuilding article; browser search index returned relevant snippet but not page-accurate text.
- DAGA 2004 and Fraunhofer ISMA 2019 PDFs were not inspected page-by-page in this pass. Figure numbers, apparatus labels, and error bars remain to verify.
- Braasch 2008 full text and Meyer & Wayne 1961 full proceedings were not obtained; only citation/abstract trail available.
- Patent primary texts for Hope-Jones/Willis and original *Diapason* report behind Skinner speed comparison not retrieved. All timing assertions above are provisional or explicitly anecdotal.
- No raw WAV/CSV data from Pykett or Lars was downloaded in this research step. Pykett's methods and figures were read from the article; Lars's page describes an exploratory spectrum workflow.
- Search coverage was broad but not exhaustive across historic German periodicals (*Zeitschrift für Instrumentenbau*, *Organ*, *The Musical Times*), French organ journals (*L'Orgue*, *La Tribune de l'Orgue*), patents, and archives. Next search should target digitized full-text archives, Google Books/Internet Archive/HathiTrust and patent image facsimiles using period spelling variants; record exact issue/page before citation.

## Source index (direct links)

1. Pykett, “Swell boxes and swell pedals—Part 1: Their effect on organ pipe sounds” (2023; figures 1–3, sections named above): http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm
2. Pykett, Part 2: mechanisms (historical operators): https://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part2.htm
3. Pykett, “Willis's Infinite Speed and Gradation Swell Control System”: https://colinpykett.org.uk/speedandgradation.htm
4. Pykett, “Swell Control in Electronic Organs” (125 ms circuit is a design choice): http://www.colinpykett.org.uk/swellpedal.htm
5. Braasch et al. (2008), DOI 10.1121/1.2828062: https://doi.org/10.1121/1.2828062
6. Braasch & Rossing (2004 abstract): https://pubs.aip.org/asa/jasa/article/116/4_Supplement/2514/536712/A-comparison-of-different-expression-devices-in
7. Meyer & Wayne (1961), DOI/article page: https://pubs.aip.org/asa/jasa/article/33/11_Supplement/1652/740797/Attenuation-of-Pipe-Organ-Tone-by-Swell-Shutters
8. DAGA 2004 proceedings PDF: http://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf
9. HAL thesis on variable French facade aperture (2022): https://hal.science/hal-03838112v1/document
10. TEL thesis on radiation/buffet/swell box: https://theses.hal.science/tel-04346567
11. Angster, Rucz & Miklós, Fraunhofer IBP/ISMA 2019: https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf
12. Villegas Curulla et al., directivity of small buffet, DOI 10.58874/saat.2022.205: https://doi.org/10.58874/saat.2022.205
13. Lars, three swellbox measurements and methods: https://familjenpalo.se/vpo/swellbox-modeling
14. Tickel, “Swell Box Design and Construction,” AIO/Journal of American Organbuilding (Feb. 2019): https://www.leekpipeorgans.com/wp-content/uploads/2019/05/Swell-Box-Design-and-Construction.pdf
15. Skinner, *The Modern Organ* (1917), “The Swell-Box”: https://www.craftsmanpipeorgans.com/library/skinner-modern-organ-1917/03-the-swell-box/
16. Eule, St. Nikolaus Brauweiler (5 cm box, three faces, independent side shutters): https://www.euleorgelbau.de/brauweiler-eule-orgel
17. Eule, Belgorod (5 cm box): https://www.euleorgelbau.de/de/orgeln/arbeiten/belgorod-philharmonie
18. Schoenstein, Double Expression System (near-90° shade target, nested boxes): https://schoenstein.com/sound
19. Ruffatti, Hyperdynamic Expression Box (closed-box reflections claim): https://ruffatti.com/en/research/the-hyperdynamic-expression-box/
20. Heuss VII motor specification: https://www.ottoheuss.de/en/Swell-engine-VII/3010500
21. Mander forum, shutter mechanisms/speed anecdotes: https://mander-organs-forum.invisionzone.com/topic/799-swell-shutters/
