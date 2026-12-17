# Deep dive: capturing and reproducing an organ as a distributed directional source

**Scope.** Research for Schwellwerk on organ source extent/directivity, case and chamber transfer, phase-coherent capture, multi-position SRIRs, wet-sample inversion, inter-channel timing, and objective validation. This supplements rather than repeats `11-room-acoustics-reverb.md`, `21-sample-set-production.md`, and `31-radiation-spatialization.md`. Claims below distinguish directly measured evidence from engineering inference. “Organ capture” is not synonymous with a room IR: the source is a large, frequency-dependent, structured radiator, and changing the source excitation changes which paths and structures are excited.

## Executive conclusions

1. **A single organ-to-seat transfer function is not the transfer function of the organ.** It is one spatially weighted sum of pipe radiation, case/chamber transmission, room paths, microphone response, and position. A distant stereo recording is a useful reference perspective, not a neutral source asset.
2. **Capture source and room separately where possible, but preserve measured organ-to-room references.** Controlled sweeps through a loudspeaker at several organ radiation zones characterize room paths; they do not reproduce each pipe’s directivity or case excitation. Conversely, pipe recordings in the case contain useful case coloration but are not dry. The most informative campaign records both.
3. **Keep all channels on a common clock and preserve absolute inter-channel delay.** Do not independently trim, resample, denoise, or “phase align” perspectives. Relative arrival time is spatial information. Correct only known fixed hardware latency, retain measured propagation delay, and document the correction.
4. **Use a modest, measured source basis rather than pretending every pipe is independently localized.** Begin with microphones/virtual-source groups corresponding to physically distinct cases and divisions. The published Suret-organ auralization test found the all-eight-source condition best overall, but a central source could be comparable at much lower cost; six clustered sources were not consistently equivalent. No universal source count follows from that one organ.
5. **Case effects are real, frequency- and direction-dependent, and incompletely characterized.** Kinzey’s controlled cased/uncased recording and recent buffet directivity work support measurable spectral blending and projection changes. Do not infer a universal “case EQ” or horn model. Chamber depth and apertures can shadow high frequencies; the room can confound in-situ directivity measurements.
6. **Wet-source separation is ill-conditioned and often non-identifiable.** Given only a wet pipe recording, both source and room are unknown; there are infinitely many factorizations. Deconvolution can estimate a dry signal only with additional measurements/priors and regularization, and cannot reliably undo source-specific, time-varying, nonlinear, or spatially varying coupling.
7. **Validate the whole chain at held-out seats and musical excerpts, not only with RT60 or a pretty polar plot.** Include channel timing, bandwise decay, direct/early energy, width/lateral measures, binaural cues, spectral balance, and blinded listening. Preserve raw recordings and a reproducible measurement manifest.

## 1. Evidence audit of the prior research

### Claims that are well supported

* Pipe-organ sound is a distributed source, and source geometry matters. The 2023 auralization work captured eight close microphone signals inside the buffets plus a binaural reference 9 m away, then rendered mono-to-binaural BRIR paths from one, three, six, or eight source positions. The eight-position version was generally most successful, while a single central source sometimes matched it; intermediate reduced mapping did not reliably do so. Stimuli were normalized and time aligned; all renderings were systematically narrower than the reference. These are findings for one Suret instrument/church and one protocol, not evidence that eight is generally optimal. [A]
* Buffet/case response is not a simple scalar gain. A 2023 proxy-plus-in-situ study measured a 134 × 98 × 58 cm plywood proxy (PVC scatterers) and a 255 × 230 × 100 cm positive-organ buffet. It used exponential sine sweeps, anechoic proxy measurements and in-situ measurements over the church nave; receiver spacing was 5 cm (proxy line) and 20 cm (organ), over angular spans up to ±65°. Short 4.7 ms windows isolated transient/direct behavior; 208 ms windows included early reflections. Reported low-band lateral energy, tower-related lateral propagation around 1 kHz, attenuation/diffusion by inner pipes, and 5–10 dB high-frequency lobes/front-lateral differences. The authors explicitly caution that the proxy’s regular cylinders do not reproduce real pipe forests and that room reflections confound the organ measurement. [B]
* Kinzey’s controlled studio-organ comparison (case installed versus removed; same instrument/room, pipe sounds at multiple positions, matching Bach prelude/fugue registration) found stronger lower harmonics relative to higher pitches with casework and listeners distinguished the recordings, describing better blending of high notes when cased. The available JASA abstract does not give enough numerical detail to convert that result into an EQ prescription. [C]
* The eight-source study used measured close-mic signals and a simulated geometric room model, 800,000 rays, KU-100 HRTFs, and a KU-100 reference at 9 m. Its own limitations matter: microphones were inside buffets, depth of individual ranks was not represented in the map, and close-mic attacks could make the result narrow. This is not a comparison of eight independent pipe captures against a calibrated full MIMO organ-to-seat transfer matrix. [A]
* MusicSphere’s Heers campaign is a valuable modern example of measurement scale: five excitation loudspeakers, four Genelec 8341A plus an omnidirectional source; three speakers symmetrically in front of the organ just below facade mouths, another behind the organ, and omni behind the altar. A separate dataset description reports a 7-channel spherical array, robotic positioning at 152 nave locations, exponential sweeps, and five source positions. It also documents synchronized Earthworks M30 microphones/MOTU 8M interfaces with AVB and fixed 20 dB preamp settings for organ captures. This is a dataset precedent, not proof that the loudspeaker-excited SRIRs fully model pipe radiation. [D]

### Claims to qualify or retract

* **“More source positions always improve realism.”** Not supported. The organ auralization listening test is mixed: eight was strongest overall, one was sometimes comparable, and six did not reliably approximate eight. Source count should be empirically selected per instrument, capture basis, room, and output format.
* **“A central room IR can represent a large organ.”** Only as a cost-saving approximation for some uses. A conventional IR measured from a center loudspeaker lacks the organ’s distributed directivity, aperture/case scattering, and potentially different source-to-receiver paths. The multiple-source RIR-estimation literature treats a representative RIR as an effective room descriptor for a particular task; that is not an exact physical decomposition of a distributed organ. [E]
* **“Phase align perspectives before mixing.”** Dangerous if interpreted as aligning acoustic arrivals. Such alignment destroys real inter-channel timing differences and changes stereo width/localization. Correct electronics latency and channel skew, not propagation delay. “Phase coherent” means simultaneous common-clock capture and traceable timing, not forcing every impulse peak to coincide.
* **“A dry sample plus generic IR restores the original organ.”** Not generally. Close microphones inside a buffet record a local rank mixture plus case cavity response and occlusion. A generic room IR cannot reverse that coloration. A measured IR is valid only for its excitation location/directivity, receiver position/orientation, source/room state, and linear stationary assumptions.
* **“Deconvolution can recover dry pipes from wet samples.”** This is an inverse problem with unknown excitation and unknown transfer path. Unless the room path is known independently and is sufficiently invertible over the signal bandwidth, the result is non-unique or noise-amplifying. Do not promise clean dry assets from ordinary stereo wet sample sets.
* **“Casework adds warmth/resonance” as a general law.** The 1972 case-design thesis reports builder principles and acoustic reasoning, while Kinzey’s abstract reports a particular controlled comparison. Treat “warmth” as an interpretation, not a universal measured response. The modern buffet study instead emphasizes cavity, apertures, scattering, and frequency-angle dependence.
* **“A microphone pair samples directivity.”** A stereo or surround sample-set perspective samples one or a few receiver positions. It is not a polar directivity measurement unless the source is held fixed and the receiver samples a calibrated angular field, or vice versa.

### Important omissions identified

Prior notes correctly recommend spatial metadata and SRIRs but under-specify: clock and timing calibration; excitation-source equivalence; direct-versus-room transfer factorization; position/orientation registration; array spatial aliasing; room-state/occupancy; multi-position interpolation; measurement uncertainty; regularized inverse limits; and held-out validation. This note makes these explicit.

## 2. Measurement model and identifiability

For pipe \(p\), microphone channel \(m\), listener position/orientation \(r\), and time \(t\), a useful linear approximation is

`y[m,r,p](t) = h_room[m,r; source-position, source-directivity](t) * h_case[m; p, pipe-layout](t) * s[p](t) + n[m](t)`.

This factorization is conceptual: case, pipe field, and room are coupled boundary-value problems and do not always factor into independent LTI filters. The physical pipe source is itself direction- and frequency-dependent. If multiple pipes sound, the microphone receives a sum over pipes; when pipes interact through shared wind or close acoustic coupling, the independent-source assumption can fail too.

From one wet waveform \(y\), with both \(s\) and \(h\) unknown, the factorization is non-identifiable: for any suitable invertible filter \(q\), \(s'=q*s\) and \(h'=h*q^{-1}\) produce the same observation. Multiple notes do not by themselves solve this, because each pipe has a different source spectrum and the room/case paths can vary with position and direction. More microphones help only if their transfer paths are known/parameterized and the source signals have sufficient independent excitation. A sample-set producer generally has isolated-note excitation but not independent measurement of each pipe-to-listener Green’s function.

Three distinct assets therefore merit different labels:

1. **Pipe waveform capture**: a particular pipe (or stop combination) at a specified mic position with its complete local acoustic coloration.
2. **Source/case radiation measurement**: frequency-dependent angular transfer from a controlled pipe or representative pipe group through the case.
3. **Room SRIR**: a directional room response between stated source and receiver coordinate/orientation, for a stated source radiator and room state.

Calling all three “IR” invites false composability.

## 3. Apparatus and acquisition protocol

### 3.1 Synchronization and channel integrity

* Use one multichannel ADC clock for all sample-set perspectives and array channels where practicable. For distributed interfaces, use a genuinely shared clock/word clock or documented synchronized transport; do not assume independently clocked recorders remain phase stable through a long take.
* Record a common electrical loopback/impulse at session start and end, and after any hardware/sample-rate change. This measures fixed input/output delay and drift. Preserve raw files; record channel IDs, gain, polarity, sample rate, clock master, ADC filter/latency, and any resampling.
* Verify polarity with an electrical pulse and an acoustic broadband source before organ recording. Measure channel-to-channel delay using the same source at a symmetric reference position; distinguish hardware skew from acoustic ITD.
* Do not normalize each channel independently, trim each file to its first transient, or run independent noise reduction. All can change inter-channel level, phase, envelope, or noise covariance. If denoising is necessary, apply linked multichannel processing and retain untreated originals.
* Calibrate mic sensitivity (or at least matched relative sensitivity) with a calibrator; record orientation, capsule coordinates, polar pattern, height, and axis. For an array, record its center and orientation in a room coordinate system and maintain that frame across receiver moves.
* Record a slate and long room/noise segment on every setup. Log temperature, humidity, HVAC/blower state, occupancy, wind pressure, tuning state, doors/shutters, and instrument registration.

An acoustic arrival delay is not an error to be removed. For two mics separated by 1 m, the maximum free-field delay is about 2.9 ms at 343 m/s; a 10 cm path difference is about 0.29 ms. At 48 kHz those correspond to ~140 and ~14 samples. Such differences can materially alter stereo summation, especially at high frequencies.

### 3.2 Source excitations: what each measures

**Exponential sine sweep (ESS)** through a calibrated loudspeaker is appropriate for room IR measurement: record the electrical reference and microphone channels; deconvolve with the inverse sweep; inspect harmonic-distortion responses separated in time; retain the direct response and full decay. ESS has high SNR and separates harmonic distortion from the linear response under standard conditions. It characterizes the loudspeaker-to-mic path, not automatically pipe-to-mic transfer.

Use multiple source radiators:

* A directional loudspeaker at the facade radiation zone, aimed/oriented to represent the facade; one at each major division/case aperture; one in/behind a chamber where accessible.
* An omnidirectional source at a conventional room-acoustics reference location for comparison with ISO 3382-style room parameters.
* Where safe and feasible, actual pipe tones / pipe clusters at representative locations, or calibrated miniature sources placed at representative pipe mouths. A loudspeaker outside the case cannot recreate the internal case field.

Document source directivity and orientation. A dodecahedron is only approximately omnidirectional and has frequency-dependent directivity; a monitor loudspeaker has strong directivity. Source substitution can make two measured “room IRs” non-comparable. For organ-specific source paths, record the actual pipe or a characterized radiator rather than treating a room-statistics source as the organ.

**Actual organ excitation** complements sweeps: record isolated notes from representative open flues, stopped flues, reeds, façade pipes, interior ranks, and pipes at different heights/depths, plus selected clusters/registrations. Capture simultaneous close/case/front/nave microphone channels. These measurements retain source/case interaction but are not a universal room IR because the pipe waveform and source directivity are not known independently.

### 3.3 Multi-position receiver and source grid

Recommended minimum campaign for a reusable instrument+room model:

* **Receiver grid:** organist/console, central nave, left/right nave, rear nave, one under-balcony/behind-column location, and one nearer seat. At least a central seat and lateral seats are needed to identify spatial variability; do not use a spatial average as if it were one realizable seat.
* **Receiver orientation:** at each primary seat, record array/BRIR in canonical forward orientation; if headphones/head motion are a target, add a few head orientations or a measured head-tracked solution. Store axis and quaternion.
* **Source grid:** at least one position per acoustically distinct case/division/aperture; include facade and rear/chamber excitations where physically different. Increase source count only if measured transfer functions or listening tests show meaningful differences.
* **Repeated measures:** repeat a reference source/receiver pair at the end to assess drift and repeatability. Repeat a subset after mic relocation to quantify placement error.
* **Room response:** retain each source-receiver SRIR, not merely an averaged IR. Provide any derived representative responses separately and describe the averaging method.
* **Organ captures:** simultaneous multichannel captures for all perspectives. The same pipe excitation must reach all channels in the same pass; do not record “direct” and “rear” on different nights and infer phase alignment afterwards.

The MusicSphere Heers dataset is especially relevant precedent: it made 152 receiver positions in a church and five source positions, rather than reducing the environment to one “cathedral reverb.” Its 7-channel array and robotic positioning support repeatable spatial field sampling. The dataset’s own multiple positions can be used to study spatial interpolation and seat variance, subject to its license. [D]

### 3.4 SRIR arrays and spatial limits

A compact tetrahedral array is practical for SDM-like dominant-direction estimates; spherical arrays support higher-order decomposition but need sufficient capsule count, calibration, and aperture. Array radius sets the frequency range over which spatial sampling remains useful; at high frequencies, spatial aliasing and capsule mismatch compromise direction estimates. At low frequencies, a small aperture gives poor directional resolution. State the valid frequency/order range rather than presenting DOA as exact.

SDM assigns each time sample a dominant/average arrival direction and pressure. It can represent direct sound and salient reflections well, but simultaneous arrivals collapse into a single direction; diffuse late-field samples are not literal rays. Validate with alternate array methods and listening; represent late energy statistically or with a diffuse-field model if the directional estimate becomes unstable.

For multi-position SRIR interpolation, interpolate the **field** only with an explicit model. Direct-path delay/angle should be tracked geometrically; early reflections should be matched across locations (image-source trajectories); late diffuse components can be interpolated statistically. Naively crossfading two impulse responses at different positions can comb-filter the direct sound because arrival times and phases differ. Better approaches: align only the modeled direct path while retaining the position-dependent delay as metadata; interpolate complex transfer functions with spatial regularization; or render neighboring position filters and use a carefully tested crossfade with controlled decorrelation. Never claim sample-accurate spatial interpolation from a coarse grid without validation.

## 4. Organ case, chambers, and directionality

An organ case can contribute through (a) reflection at panels, (b) aperture diffraction, (c) internal scattering/shadowing by pipe forests, (d) cavity resonances, and (e) structural vibration. A chamber adds boundary reflections and often a restricted aperture; it can alter both spectrum and angular radiation. These processes depend on pipe locations, facade geometry, case depth, panel stiffness/damping, opening fraction, rank occupancy, and frequency. A single EQ curve cannot represent the angle-dependent field.

The 2023 buffet study is useful because it separates transient-windowed radiation from a longer window containing early room effects. It found low-frequency lateral energy tendencies, mid-band effects from facade towers and interior obstacles, and stronger high-frequency lobing. But the real positive was measured in a church: the authors explicitly identify room contribution as a difficulty. Its proxy was a simplified plywood box and equal-diameter foam-filled PVC cylinders, so quantitative results are hypotheses for model development, not transferable organ constants. [B]

Kinzey’s case-on/case-off comparison is more controlled for the case question: same studio organ/room and musical material, multiple recording positions, plus listener discrimination. It supports the audibility of casework and altered harmonic balance, but its published abstract does not expose enough setup/results for a detailed response model. [C]

For practical capture:

1. Map each division and pipe row in 3D as available; include facade openings, case boundaries, shutters, chamber openings, and confidence/unknown fields.
2. Measure directional transfer at multiple azimuth/elevation angles with microphones at a fixed radius (or corrected for distance), and use short windows for direct/case response plus longer windows for early room contribution. Include vertical angle—many organs radiate above the audience.
3. Compare empty/case, case with representative pipe occupancy, shutters open/closed, and chamber/open aperture states only if physically possible. Never assume an empty proxy predicts a populated case.
4. For pipes, measure representative open/stopped/reed sources across registers and orientations; retain directivity as broad frequency-band data with uncertainty rather than overfitting narrow-band lobes from one pipe.
5. In a live church, separate directivity from room only with repeated source/receiver geometries, time-windowed response, and/or an independently characterized room. State the remaining ambiguity.

### Contradictory evidence / framing

Historical organ-case design accounts describe the case as reflector and resonator and recommend shallow, audience-facing, unblocked placement. The modern buffet paper frames the observed field as pipe-source convolved with cavity/scattering/aperture and demonstrates frequency-angle effects. Kinzey finds improved blending with casework. These are compatible in broad effect but do **not** establish one mechanism as dominant for all instruments. “The case projects sound” is a design heuristic, not a universal transfer function. [B,C,F]

## 5. Wet recordings, room inversion, and double ambience

### What is recoverable

If a clean, known excitation \(x\) is played through a fixed path and its output \(y\) is recorded, one can estimate a transfer function \(h\) from \(y \approx h*x\), provided the measurement has adequate SNR, bandwidth, linearity, and stationarity. That is the purpose of swept-sine IR capture.

If only a wet organ sample \(y_p\) is available, \(y_p = h_p*s_p\), and neither the pipe source nor its path is known, there is no unique dry \(s_p\). If a common room IR \(h\) is independently measured and sufficiently matches the pipe-to-mic path, regularized inverse filtering can produce an estimate:

`S_hat(f) = H*(f) Y(f) / (|H(f)|^2 + λ(f))`.

This suppresses inversion near spectral nulls but cannot recover energy erased by notches, noise, or clipping. The correct \(\lambda\) is frequency- and SNR-dependent. A single far-field IR measured with a loudspeaker is unlikely to match every pipe’s location/directivity/case coupling. Therefore “de-wet” processing should be marked estimated, retain the original, and avoid presenting the output as an authentic dry recording.

Blind deconvolution needs strong priors, multiple independent sources/observations, or known excitation. Even then, an organ’s large source extent, pipe-specific spectra, and common room tails make separation underdetermined. Source-separation methods may estimate components, but they cannot infer a physically unique per-pipe transfer from one stereo mixture.

### Double ambience taxonomy

* Wet samples plus convolution: room tail and early reflections are doubled; changing release length does not remove reverberation already embedded in attack/sustain.
* Close in-case samples plus IR: less external room tail, but case/local reflections and coloration remain; convolution adds the external path, not an inverse of the case.
* Multiple wet perspectives summed: different path delays and room balances can cause combing and exaggerated/reinforced reverberation. Keep separately routed and disclose latency/content.
* Reverb applied to rear/ambience channels: often double-counts most strongly because those channels may be predominantly room response.
* Dry pipe excitation convolved once per spatial source group: causal model, provided shared room-state tails survive note-off and the convolution path corresponds to source group and target receiver.

Capture metadata should include a measured residual-room descriptor (direct-to-reverberant ratio, early decay, bandwise decay, mic distance, first-reflection times) rather than a binary “dry/wet” label.

## 6. Rendering consequences

### Source basis and routing

Store hierarchy and uncertainty: case → division → rank → pipe. Position may be known for the case/division but not each pipe; do not fabricate pipe positions from MIDI pitch. C/C# splits and ranks that traverse cases require explicit maps. A renderer can group spatially adjacent ranks when their transfer paths are demonstrably similar.

Suggested modes:

* **Perspective-faithful:** reproduce captured stereo/multichannel perspectives with original timing. No synthetic room by default.
* **Room-placement:** use close/low-ambience sources, mapped to case/division positions, with a measured MIMO set of room paths or a hybrid geometric/FDN model.
* **Reference room:** convolve source groups with multi-position, directional responses; provide fixed-seat binaural/BRIR or calibrated loudspeaker output.
* **Legacy wet:** preserve original samples; synthetic reverb disabled by default, clearly labeled if added.

Do not create separate late reverberators for every pipe. Sum by spatial group into room buses, keep direct and early paths low-latency, and let room tails persist after voices stop. If using a measured SRIR from one receiver, label it as a fixed receiver perspective, not a movable room.

### Phase and timing rules

* Choose a master timeline and keep all captures at original sample indices.
* Remove only measured interface delay; preserve acoustic path delays and inter-microphone arrival differences.
* Resample all channels with the same filter/phase response if rate conversion is unavoidable.
* For perspective blending, offer calibrated gain and explicit delay controls; default to no hidden alignment. A user-selected “align arrivals” mode must say it changes spatial perspective.
* For room rendering, synchronize all matrix-convolution paths and account for partition latency equally; the direct sound should not arrive after the synthetic early path.
* Use impulse/correlation diagnostics and polarity checks at import. Flag unexplained offsets, channel swaps, polarity reversals, clock drift, and non-matching lengths.

## 7. Objective validation and listening

### Measurement-level QA

For every source-receiver pair, publish raw and processed data plus:

* channel sensitivity, polarity, clock skew, loopback latency, acoustic arrival time, peak and noise floor;
* frequency response and coherence for the direct window; octave/third-octave energy decay, EDT, T20/T30, C50/C80, D50, Ts, and strength/G where applicable;
* direct-to-reverberant ratio, early-reflection times/directions, lateral energy fraction / LF, interaural cross-correlation (IACC) for binaural captures, and spatial width;
* repeatability error for repeated reference measurement and uncertainty from mic/source repositioning;
* array response, calibration, spatial aliasing limits, and valid frequency range.

Use ISO 3382 room parameters for room characterization but do not mistake them for full spatial validation. Bandwise RT can be similar across seats while impulse waveform, early reflections, directionality, and localization differ substantially. The multiple-source RIR estimation paper explicitly illustrates that similar T60 responses can have different waveform shapes with source-receiver geometry. [E]

### Renderer-level blind tests

Use held-out receiver locations and musical excerpts not used to tune the renderer. Compare:

1. captured reference perspective;
2. one central source;
3. one source per division/case;
4. intermediate clusters;
5. all available source tracks;
6. generic stereo IR and measured multi-source response.

Level-match and align only fixed system latency, not acoustic direct arrivals. Test sustained chords, staccato fugue, registration changes, low pedal, high mixtures, reeds, swell movements, and repeated notes. Use trained organists and non-expert listeners; assess realism, width, distance, localization stability, clarity, tonal balance, externalization, and preference. Randomize labels and use repeated trials.

Objective metrics should be reported alongside listening and include:

* impulse/direct onset error and bandwise spectral error;
* energy decay relief and bandwise EDT/T20/T30;
* C80/early-late ratio and early reflection timing/direction errors;
* stereo IACC/width and binaural ITD/ILD/HRTF spectral-cue errors;
* channel coherence and inter-channel delay error;
* loudness-normalized spectral distance and modulation/envelope statistics.

No single score establishes perceptual equivalence. For the published Suret test, all simulated conditions were narrower than the binaural recording despite source mapping; this is a warning that matching source positions/RT is insufficient if the capture/renderer omits diffuse width or the model/reference differ in spatial cues. [A]

## 8. Actionable Schwellwerk capture specification

### Required deliverables per instrument

1. **Coordinate manifest:** room axes/origin, organ bounding volumes, cases/chambers/apertures, divisions, source-group positions, mic and loudspeaker positions/orientations, units, uncertainty.
2. **Synchronized organ tracks:** common-clock simultaneous perspectives; raw multichannel recordings; channel map; full takes before slicing; noise/HVAC captures; pitch/environment notes.
3. **Room measurements:** ESS source-receiver SRIRs at a spatial grid; include organ-relevant source locations, not just altar/center; retain separate directional array and omnidirectional responses.
4. **Directivity/case set:** representative pipe or characterized source measurements by pipe family/register and angle; case/shutter configurations where possible; short/long window products.
5. **Reference performances:** same registration recorded at organist, central nave, lateral and rear positions, with binaural and calibrated microphone references; use to validate timbre and spatial impression.
6. **Audit bundle:** raw sweeps, inverse sweep, loopback, calibration files, processing scripts/version, deconvolved IRs, channel timing report, noise floor, licenses.

### Capture order

1. Survey and photograph the instrument/room; establish coordinates and log environmental state.
2. Calibrate microphones/array and multichannel clock; record loopback and reference sweep.
3. Record stationary room noise and blower states.
4. Measure loudspeaker-based room responses from the organ/case zones to each receiver grid point; use multiple radiator types/orientations, log source response.
5. Capture actual pipe tones and representative registrations simultaneously across all mic perspectives; prioritize representative source families and positions before exhaustive chromatic sessions.
6. Repeat reference measurements and a known pipe/registration at the end to detect drift.
7. Process copies only: sweep deconvolution, timing correction for measured hardware path, common channel resampling, and separate direct/early/late annotations. Preserve absolute acoustic timing.
8. Validate with held-out performance recordings and at least one alternate seat.

### Minimum import checks

Reject/flag missing channel clocks, differing sample counts, independent channel trims, unrecorded sample-rate conversion, unexplained polarity, unknown mic geometry, missing room state, or ambiguous “dry” designation. Preserve unknowns explicitly.

## 9. Sources pursued beyond the prior notes

**[A]** “Comparing Virtual Source Configurations for Pipe Organ Auralization” (HAL full paper, 2023), methods/results and limitations. https://hal.science/hal-04306196/document

**[B]** “Directivity of a small pipe organ buffet” (SAAT 2022 proceedings; full text), apparatus, windows, angular sampling, frequency-band observations, and limitations. https://www.eaa-saat.eu/SAAT2022/atti/sat_205.pdf ; DOI https://doi.org/10.58874/saat.2022.205

**[C]** Bertram Y. Kinzey Jr., “Preliminary observations of the influence of casework of pipe organs on room acoustical fields,” *JASA* 74, S114 (1983), abstract/full abstract PDF. https://pubs.aip.org/asa/jasa/article/74/S1/S114/734428/Preliminary-observations-of-the-influence-of ; https://pubs.aip.org/asa/jasa/article-pdf/74/S1/S114/11958558/s114_2_online.pdf ; DOI https://doi.org/10.1121/1.2020759

**[D]** MusicSphere, “Room and Organ Acoustic Measurements of Sint-Martinus Church Heers” dataset, including SRIR spatial positions and instrument measurements. https://zenodo.org/records/22111389 ; Part 1 SRIR metadata https://zenodo.org/records/22686848

**[E]** “Room Impulse Response Estimation in a Multiple Source Environment,” arXiv:2305.15898. Useful for representative-RIR estimation and its effective-model framing; not organ-specific. https://arxiv.org/abs/2305.15898

**[F]** “Some Acoustical Considerations in the Design of the Contemporary Organ Case” (1972, UNT dissertation/thesis full text). Historical design claims about placement, case depth, apertures, reflection/resonance; treat as design literature rather than a modern controlled measurement. https://digital.library.unt.edu/ark:/67531/metadc2017045/

**[G]** “Locating Image Sources from Multiple Spatial Room Impulse Responses,” *Applied Sciences* 11(6), 2485 (2021), full text. Multi-source/multi-receiver SRIR acquisition, DOA, array orientation and timing calibration discussion. https://www.mdpi.com/2076-3417/11/6/2485

**[H]** Tervo, Pätynen, and Lokki, “Spatial Decomposition Method for Room Impulse Responses,” AES full paper PDF. SDM assumptions and listening-test framing. https://www.audiolabs-erlangen.de/media/pages/resources/aps-w23/papers/96d02588c5-1663358627/sap_Tervo2012.pdf

**[I]** “Auralization based on multi-perspective ambisonic room impulse responses,” *Acta Acustica* (2020), full text; measured multi-perspective directional responses, spatial grids, and limits of fixed-orientation BRIRs. https://acta-acustica.edpsciences.org/articles/aacus/full_html/2020/06/aacus200038/aacus200038.html

**[J]** “Radiation patterns of a multiple slit system and applications to organ buffet modeling,” HAL (2022), full text; anechoic facade/scattering experiments and measurement geometry. https://hal.science/hal-03700814

**[K]** “ChurchIR: A Dataset of Multichannel Church Impulse Responses for Spatial Audio Research,” EUSIPCO 2025 full paper; 4th-order mic, 30 receiver positions, three source locations. Useful general-church benchmark rather than organ-specific response. https://eurasip.org/Proceedings/Eusipco/Eusipco2025/pdfs/0000161.pdf

**[L]** “Spatial Room Impulse Response Processing for Virtual Acoustics,” dissertation/full text (Chalmers), methods for SRIR estimation and moving arrays. https://research.chalmers.se/publication/551748/file/551748_Fulltext.pdf

**[M]** “Direct and Residual Subspace Decomposition of Spatial Room Impulse Responses,” arXiv full text, measured-SRIR case study and limitations of broadband directional decomposition. https://arxiv.org/abs/2207.09733

**[N]** “Impulse response reverb as a tool for voicing organs,” *JASA* (2009), abstract; measured IRs can support organ voicing at different positions, but the abstract alone does not supply enough method detail for performance claims. https://doi.org/10.1121/1.4783682

**[O]** Hauptwerk IR convolution guide, producer-facing discussion of wet recordings, causality, room capture burden, and IR use. It is a vendor/community report, not a peer-reviewed source; treat normative claims such as “gold standard” skeptically. https://vpoinstitute.org/hauptwerk/hw4-5-basic-ir-reverb-guide/200803_IR_reverb_guide_v102.pdf

## 10. Gaps to log / next research pass

* Full acquisition paper and raw measurement appendices for the Suret-organ auralization experiment: exact mic capsules/calibration, channel synchronization, room-model validation, and per-condition listening statistics should be extracted from the PDF before treating effect sizes quantitatively.
* Kinzey JASA full paper is subscription-restricted; the abstract establishes the comparison but not numerical spectra, mic positions, or listening-test design. Obtain institutional/full-text access if possible.
* Need a controlled study of the *same* real organ captured simultaneously at case interior, facade, and multiple nave seats, with an independently measured multi-input/multi-output transfer set and blind resynthesis evaluation.
* Need published data quantifying phase/time alignment errors in multi-perspective organ sample sets and their perceptual consequences; present recommendations follow standard acoustical measurement logic, not an organ-specific experiment.
* Need a practical threshold study for spatial cluster count by organ width, seat distance, and output format; existing eight-source evidence is one organ/room.
* Need more primary work on wet organ sample deconvolution. Current literature supports the inverse-problem caveat, but no cited study demonstrates reliable recovery of per-pipe dry signals from commercial wet sets.
* Need direct comparison of measured versus simulated organ-case/chamber transfer functions including vertical directivity, multiple shutter states, occupied church, and pipe-density variation.
* MusicSphere / ChurchIR datasets require license and provenance checks before redistribution or bundling; links here are research references, not permission.
