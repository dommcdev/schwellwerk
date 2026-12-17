# Pipe radiation, organ cases, and spatial rendering

## Summary

A pipe is not a point source, and an organ is not a flat stereo image. An open flue pipe radiates primarily from its mouth and open top; these coherent sources have frequency-dependent relative phase and strength. The result ranges from near-omnidirectional low partials to lobed patterns and strong cancellation zones at higher partials. The pipe’s surroundings then matter: neighboring pipes scatter and shadow the sound, while the case, facade, division enclosure, and room reshape it again. Measurements of organ buffets show that their directivity is frequency dependent and cannot be reduced to a single “front-facing” response [1–5].

For virtual organs, conventional per-rank stereo panning is a useful, inexpensive compatibility feature, but it does not reproduce propagation, head-related cues, source depth, pipe directivity, or the different acoustic positions of divisions. At the other extreme, simulating every pipe as an independently modeled source is expensive and can suggest spatial detail unsupported by the recordings. A strong design is hybrid: preserve the microphone perspective(s) actually captured; optionally map ranks or grouped pipe positions to a low number of spatial sources; convolve those sources with measured or modeled room responses; and provide binaural, loudspeaker-array, and multichannel outputs. A recent auralization listening test found that using a separate room response for each in-case microphone source performed best overall, but one central source often performed comparably at much lower cost; intermediate clustering was not reliably equivalent [6]. This cautions against assuming that “more sources” always wins.

## Detailed findings

### 1. The pipe as a radiator

#### Open and stopped pipes

The open flue pipe has two dominant radiating apertures: the mouth and the open top. A 2017 intensity-mapping study directly observed both sources and found that their fields interact over the pipe’s height; measured energy from an open pipe travelled horizontally farther than from the tested stopped pipe and had a downward component. For the stopped pipe, emission was concentrated at the mouth and directed more upward as measurement height increased [1]. These are measured field patterns, not a universal fixed polar plot: the geometry, harmonic, pipe, and measurement point all matter.

The mouth and top behave approximately as coherent, separated sources. At a pipe resonance they can reinforce in some directions and cancel in others. In measured open-pipe data, odd partials were in phase at the two ends and even partials out of phase; a plane near half the pipe height exhibited strong cancellation for the second harmonic [2]. Coltman’s anechoic experiment on a double-ended pipe likewise found sharp nulls in the symmetry plane, showing that the unblown end is a substantial radiator [3]. Thus “dipole-like” is a good low-frequency intuition, not a complete model for all harmonics and angles.

The relative source strength changes with harmonic. In one set of voiced C4 diapason pipes, the top and mouth were of similar strength for the first four harmonics, the top was stronger for the fifth and sixth, and the mouth was stronger from approximately the eighth partial. The study reports lower harmonics as roughly circular in the horizontal plane, with increasing directionality at higher frequencies [2]. These values are a particular experiment, not a universal crossover rule: pipe scale, mouth dimensions, voicing, ears, construction, and frequency all affect the result. The mouth’s upper lip can also vibrate and contribute to radiation; the same work reports notable lip vibration for the first four harmonics [2].

A more recent point-source comparison models the open flue pipe as two end sources with phase reversal at resonances. For low frequencies/small Helmholtz number, the simple dipole model reproduces measured patterns well. At higher frequencies, the apertures become more directional and side-lobe alignment becomes difficult; reported discrepancies exceed 10 dB in some high-frequency regions even when general pattern shapes remain similar [4]. A practical implication: a VPO can start with two-source physics or a compact directivity table, but should not claim exact high-partial directivity from a low-order dipole approximation.

Stopped pipes are structurally different: without the open top source, mouth radiation dominates. The 2017 study reports that open-versus-stopped construction changes not only frequency and level but also energy-flow direction [1]. Reed pipes, flue pipes with unusual mouths, and pipes strongly coupled to a case need their own characterization; applying one generic flue-pipe polar pattern to all ranks would be unjustified.

#### From individual pipe to chest

Inside a rank, pipes are not acoustically independent. Adjacent pipes and ranks form a scattering/obstruction field. Large pipes can block smaller ones; spacing, stagger, chest rows, facade pipes, and openings determine which direct paths reach the listener. A 2023 proxy-buffet/in-situ study reports lateral energy predominance at low bands, a growing influence of pipes at 1 kHz, lateral propagation associated with facade round towers, and attenuation/diffusion from inner pipes [5]. The organ buffet is therefore a spatial filter and scatterer as well as a support structure.

Traditional pipe layout is driven first by windchest, action, scaling, tuning, and architecture, not by a regular spatial grid. Ranks may run in lines parallel to the facade; pipes may be divided into C and C-sharp sides, arranged chromatically, or placed in flats and towers. Large pipes can be displaced from the chest, and mitered pipes permit long speaking lengths to fit a constrained height/depth. These arrangements break any simple mapping from MIDI pitch to left-right position. The same note in two ranks can be in different places; one rank can alternate or split around the case. A digital model needs an explicit spatial map if it wants this information.

### 2. Case, divisions, and room

#### Casework and facade

The case is neither acoustically irrelevant nor an ideal horn. A controlled comparison of cased and uncased organ recordings found louder lower harmonics relative to higher pitches with the case in place, and listeners identified a difference in blending of high-frequency notes [7]. A historical acoustical-design study describes the case’s accepted practical functions as reflecting sound toward listeners and contributing resonance/blend, while emphasizing that success depends on the particular room and placement [8]. The role of the case as passive reflector versus actively vibrating resonator remains debated [9].

Case depth, open apertures, facade geometry, and internal partitions shape projection. The 1972 design study recommends shallow, audience-facing enclosures and warns that deep or blocked layouts reduce direct sound; it describes convex facade arrangements as aiding projection and concave arrangements as hindering it, while noting these are design tendencies, not universal acoustic laws [8]. The modern buffet study supports a frequency-dependent view: facade towers and inner pipe obstacles measurably alter angular propagation [5]. Modeling a case as a single EQ curve misses these angular and spatial effects.

#### Werkprinzip and division placement

Werkprinzip designs often make divisions visually and acoustically distinct in height, depth, and facade location. The Rückpositiv is close to the audience and projects from behind/near the player; the Hauptwerk is higher and typically speaks over lower divisions; upper works project from greater height/depth; Pedal towers flank the manuals and can give low-frequency support from both sides. These are broad architectural tendencies, not fixed coordinates. The older case-design study notes that a Rückpositiv can be too close to listeners in a small room, and that widely separated divisions can make sound seem to jump laterally [8].

Horizontal, chambered layouts can place one division behind another. The resulting obstruction filters high frequencies and reduces direct sound; vertical, shallow layouts in which divisions are not directly behind each other tend to deliver more direct sound and clarity [10]. The familiar Werk names do not guarantee positions: an enclosed Swell behind a Great, an elevated Oberwerk, and a remote Pedal all have distinct direct-to-reverberant ratios and paths.

#### Room placement and acoustic context

An organ in a reverberant church is heard through the combined source, case, room, and receiver geometry. The direct field varies with position; early reflections and late reverberation then blend and diffuse it. A free-standing organ, an organ in a shallow case, and an organ in a deep chamber do not produce interchangeable sound at the same nominal microphone distance. Historical design guidance emphasizes speaking toward the audience without obstructions and taking room-specific placement seriously [8]. The challenge for virtual-organ capture is that a microphone records one point/perspective in this entire chain, not an abstract “pipe sound.”

### 3. How sample-set microphones encode space

Microphone choices determine what can later be rendered. Close microphones inside the case capture articulation and reduce room reverberation, but hear a highly local mixture of nearby ranks, internal reflections, and pipe obstructions. Distant microphones capture the room’s integrated sound and division blend, but bake in the original room’s reverberation and direction. Neither is a neutral representation.

A documented 55-stop church-organ recording used separate close stereo microphones for the Hauptwerk, a separate microphone for the narrower Rückpositiv, and a spaced omnidirectional pair in the nave for room sound [11]. Another research project recorded dry signals with several microphones distributed within organ buffets and simultaneously recorded a binaural reference in the nave; the inner captures had clearer transients and less reverberation, while the external capture included room acoustics [6]. The latter study notes that the depth of individual ranks relative to the facade was not represented by its microphone-position map, and that close-mic attacks may make auralized results seem narrower than the distant reference [6].

“Surround” sample sets often mean multiple recorded perspectives of the same ranks (for example front/rear microphone positions), rather than microphones sampling an anechoic pipe directivity sphere. Hauptwerk’s guide describes routing such perspectives to separate speaker pairs, and also distributing virtual pipework across multiple speaker pairs or separate impulse-response reverbs [12]. This is valuable but fundamentally perspective-based: the recordings preserve the source-room coloration and mic response at the capture point.

### 4. Rendering choices for a VPO

#### Stereo panning

Per-rank or per-pipe stereo panning is computationally cheap and broadly supported. It can represent a rough left-right rank map, but equal-power pan alone provides no distance attenuation, frequency-dependent air absorption, source directivity, interaural time/level cues appropriate to a listener, or room response. A pan position is also not a physical position: a pipe far back in the case and a nearby pipe can share the same pan while differing in arrival time, direct/reverberant ratio, and spectrum. For a wet sample, additional synthetic reverb can double-count the room.

Per-pipe pan is more precise than per-rank pan only if accurate position metadata exist and the sample capture has enough spatial separation to support it. Otherwise it may create a “wide MIDI keyboard” effect in which every note gets a conspicuous location, unlike the blended field of an organ. Pan should remain a user-selectable legacy/simple mode, not the complete spatial architecture.

#### Source positions, room responses, and binaural

The 2023 organ-auralization study compared one central source, one position per division, six reduced positions, and eight positions corresponding to the close-microphone tracks. The eight-source mapping was generally the most successful, while a single central source often performed as well or better at lower computational cost; the reduced-source mapping did not reliably match the all-source result. Perceived distance varied with musical excerpt and registration, and all simulated conditions were systematically narrower than the binaural reference [6]. This is unusually direct evidence for a practical design: expose source mapping as a quality/cost choice and test with musical passages, not isolated tones alone.

For headphones, binaural rendering requires left/right ear signals with direction-dependent HRTF/BRIR filtering. HRTFs encode frequency-dependent head/torso/pinna filtering and interaural timing/level differences; BRIRs add a particular room and source position. A head-tracked renderer can update direction as the listener moves, but if the source signals already contain a wet church perspective, a second BRIR can produce unnatural double reverberation. Separate dry/close and wet perspectives—or explicit wet/dry controls—are important.

#### Ambisonics and loudspeaker arrays

Ambisonics represents a sound field through spherical-harmonic components and decodes them to a speaker layout or binaural renderer. Higher order captures finer angular structure but requires more channels and remains constrained by speaker geometry and listening sweet spot. A pipe-organ performance project used third-order horizontal Ambisonics and eight surrounding loudspeakers for redistributed in-case sound; it documents the limited sweet spot and the localization problems caused by strong church reflections and precedence effects [13]. This shows both the artistic potential and the real-room caveats. For a home VPO, first/third-order Ambisonics can be an output format; it is not automatically a realistic organ model.

Wave field synthesis (WFS) uses a dense loudspeaker array to approximate a desired wavefront over a listening region, rather than a single sweet spot. It is promising for large installations and moving listeners, but requires many loudspeakers, calibration, array-aware rendering, and careful handling of finite-array artifacts. It is unlikely to be a default consumer feature. Neither WFS nor Ambisonics can recover spatial information absent from mono/stereo samples; they spatialize the available signal.

Multi-channel arrays (including the multi-pair arrangements described in Hauptwerk documentation) can distribute sections or microphone perspectives across speakers [12]. Commercial Allen/Rodgers systems are not independently documented in the sources gathered here, so specific claims about their proprietary routing or radiation models should be treated as open research. The general distinction is still useful: sending different ranks to different physical speakers creates room excitation from different positions, but differs from reconstructing the actual pipe/case wavefront.

#### A technically practical hierarchy

1. **Perspective-preserving playback:** faithful stereo/multi-perspective playback, gain/timing controls, wet/dry balance.
2. **Division sources:** assign divisions to distinct virtual positions, including height/depth, then apply per-position room responses.
3. **Rank/pipe metadata:** permit nonuniform positions based on actual chest maps, C/C# splits, towers, flats, and displaced pipes; do not infer position from pitch.
4. **Directional source groups:** use measured or modeled directivity by pipe family/register and frequency bands. Start with broad bands and validated flue/reed/stopped classes rather than sample-by-sample directivity.
5. **Listener rendering:** binaural HRTF/BRIR for headphones, multichannel speaker feeds, and optional Ambisonics encoding.

Efficient convolution can use partitioned FFT convolution, shared filters for nearby positions, and frequency-dependent low-order directivity. A room response need not be convolved separately for every pipe if spatial clusters are perceptually adequate; compare cluster counts experimentally. Keep direct sound, early reflections, and late reverberation separately controllable. Preserve latency alignment across paths so a synthetic speaker path does not arrive before a real acoustic or wet-sample path and pull the image to the loudspeaker (a documented precedence-effect risk) [13].

## Implications for Schwellwerk

- **Treat the organ as a hierarchy of source → pipe field → case/division → room → listener.** Keep these stages separable in both metadata and processing. This makes dry captures, wet captures, and user room simulation composable rather than mutually confusing.
- **Make physical position first-class data.** Store 3D positions for divisions, ranks, and optionally pipes, including non-linear rank order, C/C# sides, towers/flats, and displaced/mitered pipes. Allow uncertain positions and confidence values; do not manufacture precision where sample-set documentation does not provide it.
- **Offer at least two spatial modes.** A compatibility stereo mode should be reliable and cheap. A source-position mode should place divisions/rank clusters in a room or binaural field. More demanding per-pipe modes can be optional.
- **Model pipe-family directivity conservatively.** Validate open flue behavior against measured two-aperture patterns; use separate treatment for stopped and reed pipes. Directivity should vary with frequency and angle, not merely pan. The literature demonstrates that simple models work at low frequencies but can err substantially at high partials [1–5].
- **Do not overpromise case simulation from generic geometry.** Case response depends on pipe density, facade aperture, case depth, inner obstructions, and room. Provide measured responses or a user-tunable approximation, and label the latter honestly.
- **Support capture perspective explicitly.** Sample sets should identify mic position, polar pattern, height, distance, room wetness, and which division/ranks contribute. A “dry” rank recording from inside a case is not necessarily anechoic. Multiple perspectives should be routable without accidentally duplicating reverberation.
- **Use perceptual evaluation, not just visual rendering.** Test realistic registrations and musical excerpts at multiple listener positions. Measure localization, width, distance, clarity, and naturalness. The published auralization study’s mixed outcome for source counts shows why a simple “more positions = better” assumption is unsafe [6].
- **Prioritize speaker and headphone parity.** Use binaural BRIR/HRTF rendering for headphones; support multichannel and Ambisonics for installations; retain straightforward stereo. Head tracking and WFS can follow later once source metadata and room modeling are validated.

## Open questions

1. What minimum rank/pipe spatial metadata can organ builders or sample-set authors provide reliably, and how should uncertainty be represented?
2. How do C/C# split layouts, chest row depth, facade towers, and pipe spacing change the perceived width and spectral balance for common listening positions?
3. Which directivity model is worth the CPU cost for real-time polyphony: measured frequency-band polar tables, two-aperture analytic sources, or learned/fit models per pipe family?
4. Can practical in-case microphone arrays separate pipe radiation from case scattering sufficiently to estimate per-division source patterns?
5. How should dry in-case samples be combined with room IRs without losing the desirable blend and transients of the original organ?
6. What cluster count is perceptually sufficient for different case sizes and rooms? The existing eight-source study covers one instrument/room and cannot establish a universal threshold [6].
7. How should binaural room simulation handle strong early reflections, head motion, and long church reverberation while preserving stable organ localization?
8. Which Allen/Rodgers multi-channel techniques are source-position rendering, and which are perspective routing or room simulation? Product-specific documentation and controlled measurements are needed.
9. Can a calibrated loudspeaker-array setup reproduce useful spatial extent beyond a single listener, and when does the complexity of WFS outperform simpler multichannel rendering?

## Sources

1. Piotr Odya et al., “Sound Intensity Distribution Around Organ Pipe,” *Archives of Acoustics* (2017). https://www.journals.pan.pl/Content/101299/PDF/aoa-2017-0002.pdf
2. “Sound Intensity Measurements of an Open Organ Pipe,” *Proceedings of the Institute of Acoustics*, ISMA. https://doi.org/10.25144/15154
3. John W. Coltman, “Sound Radiation from the Mouth of an Organ Pipe,” *Journal of the Acoustical Society of America* 46 (1969). https://pubs.aip.org/asa/jasa/article-abstract/46/2B/477/644397/Sound-Radiation-from-the-Mouth-of-an-Organ-Pipe
4. “Comparison of simulated and measured wind instrument directivities using a point source approach” (2025). https://doi.org/10.1121/2.0002185
5. “Directivity of a small pipe organ buffet” (2023). https://doi.org/10.58874/saat.2022.205
6. “Comparing Virtual Source Configurations for Pipe Organ Auralization” (2023). https://hal.science/hal-04306196/document
7. “Preliminary observations of the influence of casework of pipe organs on room acoustical fields,” *JASA* 74 (1983). https://pubs.aip.org/asa/jasa/article/74/S1/S114/734428/Preliminary-observations-of-the-influence-of
8. “Some Acoustical Considerations in the Design of the Contemporary Organ Case” (1972). https://digital.library.unt.edu/ark:/67531/metadc2017045
9. “The organ case,” in *The Cambridge Companion to the Organ* (1999). https://doi.org/10.1017/ccol9780521573092.006
10. “Some Observations of the Output and Distribution of Organ Sound,” *Proceedings of the Institute of Acoustics*. https://doi.org/10.25144/18747
11. “Erstellung und Dokumentation von Kirchenorgelaufnahmen zur Verwendung als Stimuli in virtuellen Umgebungen,” DAGA 2018. https://pub.dega-akustik.de/DAGA_2018/data/articles/000275.pdf
12. Hauptwerk, *Installation and User Guide*. https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkInstallationAndUserGuide.pdf
13. “The ORA project: Audio-Visual Live Electronics and the Pipe Organ.” https://scispace.com/pdf/the-ora-project-audio-visual-live-electronics-and-the-pipe-2p6h2bo01i.pdf
14. “Sound Field Analysis Around An Organ Pipe,” DAGA 2016. https://pub.dega-akustik.de/DAGA_2016/data/articles/000547.pdf
15. “Finite element simulation of radiation impedances with applications for musical instrument design,” ISMA 2019. https://pub.dega-akustik.de/ISMA2019/data/articles/000013.pdf
16. “Considering the pipe organ from a scientific and engineering perspective,” *JASA* (1998). https://doi.org/10.1121/1.423467
17. “Sound choices: Designing a pipe organ to suit its acoustical environment,” *JASA* (2014). https://doi.org/10.1121/1.4877345
18. “The spatial perception of a large pipe organ in various locations in a church computer model is investigated using multiple sources properly spaced within an organ chamber,” *JASA* (2009). https://doi.org/10.1121/1.4783821
19. “Spatial Encoding of Finite Difference Time Domain Acoustic Models for Auralization” (2012). https://ieeexplore.ieee.org/document/6214587
