# Personal websites, blogs, and hobbyist writeups on virtual pipe organs

## Summary

This source set complements the more formal technical chapters with the experiences, experiments, and trade-offs recorded by organists, sample-set creators, and open-source builders. It is especially useful for identifying where real-world expectations collide: recording a complete organ is painstaking; residual noise and room sound accumulate across polyphony; a swell pedal changes tone as well as level; sample-set memory and console complexity remain practical barriers; and technically plausible simulations can still feel wrong because listeners notice attack, tuning, variation, and spatial presentation.

The most detailed non-Pykett source is Lars Palo’s personal VPO site. His practical production notes document a repeatable path from long recordings to individual, tuned, denoised samples, and describe hands-on experiments with swell-box filters and microphone placement. Sonus Paradisi’s technical pages and blog posts provide the commercial sample-set maker’s view: long, multi-perspective recording, multiple attacks and releases, denoising, wind and coupling models, and the implications of dry versus reverberant capture. Piotr Grabowski adds a user-facing account of tuning and release controls. Rusty Pipes and OpenPipes reveal contemporary open-source priorities—streaming, portability, lower memory use, and hardware/console accessibility—while the GrandOrgue-related tools expose the ODF authoring burden.

Colin Pykett’s personal site contributes an unusually broad set of acoustical essays. Its strongest recurring lesson is that “realism” is not one algorithm: the organ, room, loudspeakers, listening room, and listener form a chain. Sampling is exceptionally effective for fixed-pitch pipes, but the recording freezes particular room and performance conditions; synthesis and physical models can add variation and interaction, but must earn their complexity by addressing audible weaknesses. Schwellwerk should treat these observations as engineering hypotheses and design requirements, not as universal measurements: some of the articles are carefully reasoned personal analyses rather than controlled peer-reviewed studies.

## Annotated sources

### Lars Palo: practical sample-set making and VPO ownership

Lars Palo’s site is a first-person record of building GrandOrgue sample sets and maintaining a home VPO. Its value is not a single novel algorithm, but the way it makes production effort, tooling, and subjective decisions concrete.

**Creating sample sets for GrandOrgue.** Palo recommends starting small (or sampling only part of a larger organ), planning the work, and treating access to the instrument as a scarce resource. His outline runs from octave-sized recordings through resampling, bit-depth conversion, individual-note cutting, and later processing. The advice frames sample-set creation as an end-to-end workflow rather than a recording session. For Schwellwerk, this supports a modular pipeline with checkpoints, resumable jobs, clear provenance, and validation at each stage; a complicated capture should not require a monolithic manual process.

**Recording samples.** Palo describes a practical balance between direct sound and room contribution. Close microphones can overemphasize nearby pipes and create an incoherent assembled sound; distant microphones can lose presence and clarity. Multiple positions may help on some instruments, but inconsistent direct/reverberant balance between divisions can make the composite organ less convincing. He recommends listening through the recording microphones, checking different divisions and pedal, and treating ODF gain balancing as a later correction—not a substitute for coherent capture. This is a useful reminder that per-pipe post-processing cannot completely repair a badly chosen spatial perspective.

**Noise reduction and octave cutting.** His rule of thumb is that a noise floor around −70 dB or better is desirable, because blower/fan noise that seems harmless on one note can become conspicuous when many pipes sound together. He makes noise profiles from dedicated “silence” sections, tests different FFT sizes and settings, and repeatedly compares reduced audio with the original. The key quality principle is conservative reduction: remove enough noise for a tolerable result while preserving the pipe. Octave-sized chunks and test notes accelerate iteration; they let a creator compare settings without processing a whole stop. This aligns with the important perceptual distinction between low noise in a solo sample and the accumulated noise bed of a full registration.

**Editing and cutting notes.** Palo keeps intermediate work at 32-bit floating point and the original sample rate until final export, to avoid repeated conversions. He uses labeled regions for batch export, listens repeatedly while refining starts and ends, and aims for clean waveform starts (including zero crossings where possible) without sacrificing natural attack or room decay. That kind of production detail is valuable to Schwellwerk’s tooling: automated segmentation should make boundary decisions inspectable and editable, preserve source audio, and offer rapid auditioning rather than pretending every onset can be solved perfectly by a detector.

**Pitch metadata and tuning.** Instead of destructively pitch-shifting recordings, Palo embeds the measured pitch in WAV metadata and tells GrandOrgue the rank’s harmonic number in the ODF. He describes batch pitch detection followed by manual review, using FFT, harmonic product spectrum, and time-domain estimates; for ambiguous cases he checks the spectral fundamental in Praat. Releases can inherit the pitch metadata of their corresponding attacks. The architectural lesson is to separate measured source pitch, rank semantics, temperament, and user tuning. They are different layers and should not be collapsed into destructive sample edits.

**Swell-box modeling and comparisons.** Palo notes that the traditional GrandOrgue swell model scaled amplitude, while a real enclosure changes frequency response. He tested shelf and low-pass alternatives, recording clusters at several shutter positions and comparing spectra. In his examples, the response differed notably by organ: reductions around 400–500 Hz and upper treble were not uniform, and one enclosure showed much less attenuation in the highest frequencies than the others. The comparison page presents listening examples rather than claiming a universal filter. This makes the right design point for Schwellwerk a calibrated, per-enclosure response curve (possibly with a simple model as fallback), not a single “swell equals volume” assumption.

**IR recordings and equipment.** Palo publishes church impulse responses in several formats and documents modest computer hardware that could run GrandOrgue, while noting that CPU and RAM constrain loaded sample sets and simultaneous voices. These pages offer practical evidence for offline room capture and for the historical reality that acceptable organ operation has not always required top-end hardware. The product opportunity is to make resource use legible and graceful: let users trade memory, streaming latency, and processing quality rather than fail at load time.

### Sonus Paradisi / Jiri Zurek: sample-set production, playback, and room adaptation

Sonus Paradisi’s technical pages are product-oriented, but unusually explicit about capture and modeling choices. They are particularly valuable as a counterpoint to both “just record the pipes” and “model everything” approaches.

**Sampling process.** The described capture chain uses high-quality microphones and converters, long recordings (often several seconds per pipe), and multiple perspectives, with rates and bit depths appropriate to the production. It captures attacks, releases, mechanical and wind sounds, and—in selected sets—separate tremulated material. Distinct release recordings at different durations allow note-off behavior to respond to articulation. Multi-channel perspectives can expose direct and diffuse sound rather than baking one stereo image into every note. This is a high-fidelity but data-intensive strategy; Schwellwerk should support a rich source format while making compact and streamed renderings possible.

**From samples to model.** The production notes describe denoising, loop selection, phase-aware release handling, random selection among loops, and real-time models for wind pressure, pipe coupling, and swell enclosures. The wind model approximates pressure changes as notes are played and released; coupling begins with small pitch differences and lets pipes settle toward one another; the enclosure model uses measurements from shutter positions to reproduce both level and spectral changes. These are not claims that the virtual organ recreates every physical mechanism. Rather, the sample remains the tonal foundation and lightweight models supply selected interactions. This hybrid strategy is directly relevant to Schwellwerk’s target: spend computation on audible, state-dependent behavior instead of replacing well-captured pipe spectra wholesale.

The same notes acknowledge compromises. Multiple samples, long releases, surround perspectives, and tremulant recordings increase storage and memory. A modeled tremulant may save memory, but the sampled result can retain a character that a generic oscillator misses. Loops and releases require coordination, and residual noise becomes more apparent when many voices overlap. The design implication is not to mandate one representation. Support per-rank or per-stop choices—recorded tremulant, modeled modulation, or a hybrid—and make memory and CPU costs visible.

**Playing model and project aims.** Sonus Paradisi describes its models as playable representations and research/conservation artifacts, while explicitly acknowledging that a model necessarily simplifies the original organ. That qualification is valuable: Schwellwerk should present modeled behaviors as controls with documented scope, not imply physical exactness. Compatibility with established sample-player ecosystems also matters to adoption, but compatibility should not force the internal architecture to inherit every legacy assumption.

**Tuning workflow.** A Sonus Paradisi tuning article recommends disabling random pitch error and other randomization when a user wants to diagnose tuning, choosing a defined temperament rather than preserving every recorded deviation, and optionally disabling wind and coupling effects during calibration. It also argues that small imperfections and detuning contribute to the impression of a living instrument. This suggests distinct “calibration” and “performance” states: users need a reproducible, deterministic way to tune, but should be able to reintroduce controlled variation afterward.

**Surround and dry sample sets.** The surround discussion emphasizes that a reverberant recording played in another reverberant room compounds two acoustic signatures. Truncating releases does not remove room characteristics already present in attacks and sustains, and can make decay unnatural. The proposed remedy for a highly reverberant venue is a very dry capture and appropriately placed multi-channel speakers. A related dry-set post explains that convincingly dry sound is not simply a matter of moving microphones closer: timbre and spatial structure need deliberate recording and processing, with challenging stops such as trumpets requiring special attention. These observations support a first-class room strategy: distinguish dry, room-captured, and hybrid content; model early reflections and late reverberation separately where feasible; and do not promise that a reverb knob can undo captured ambience.

### Piotr Grabowski: sample-set controls from a musician’s perspective

Grabowski’s sample-set information and FAQ connect production decisions to the controls musicians actually encounter. His sets span free and paid releases, with playable limited demos; he studied sound engineering and documents organ-specific information alongside the downloads.

The FAQ says that GrandOrgue versions are not always produced when the result differs too much from the Hauptwerk version. That is a useful warning about format and engine differences: nominal file compatibility does not guarantee equivalent rendering, especially when features such as reverb controls or release behavior differ. He notes that multi-microphone perspectives can provide a closer/drier or more distant/wetter balance, whereas some captured-room properties cannot simply be dialed away. He recommends disabling release-sample scaling when aiming for the intended release behavior. For Schwellwerk, this points to explicit compatibility tests and user-facing explanations of what each engine setting changes acoustically.

### Open-source engines and hobbyist builds

**Rusty Pipes.** The Rusty Pipes project writeup explains its motivation in practical terms: the cost and restrictions associated with some existing products, and the memory burden of resident sample loading. It streams samples from storage, retaining only the beginning in memory unless the user chooses full preload. The project also describes convolution reverb, synthesized tremulant, MIDI routing, presets, recording and playback, GUI and terminal interfaces, and a REST API for custom consoles. The README identifies compatibility with GrandOrgue sets and experimental Hauptwerk support, while acknowledging missing features such as split manuals and DAW-plugin support. This is a useful modern prioritization: streaming can lower the entry barrier dramatically, but sustained polyphony makes storage throughput, voice scheduling, and predictable latency critical.

**OpenPipes and Masterpiece.** OpenPipes positions itself as a full open-source ecosystem rather than only a player. Masterpiece is presented as a free player for Hauptwerk and GrandOrgue sets, with standalone and plugin formats and broad platform support; the OpenPipes OS combines organ software, audio infrastructure, and a web interface. The project’s VPO explainer describes the core arrangement—sample library, MIDI controls, playback engine, and multi-channel audio—and stresses affordability and reuse of existing sample sets. Its material on memory-efficient playback and small computers makes accessibility a central engineering objective. Schwellwerk can learn from the ecosystem view: software, hardware, sample content, and installation are one user journey, even if they remain separable components.

**PIPE 2C and console plans.** OpenPipes’ hardware pages describe modular, daisy-chained controls: illuminated rocker tabs, preset buttons, draw-knob sensing, Hall-effect expression pedals, pedalboard modules, and a central I/O board. Its console plans range from portable to multi-manual builds and use common saw-cut panels rather than requiring CNC equipment; a browser-based designer can produce plans and cut lists. The key lesson is that console usability is constrained by fabrication and wiring as much as by MIDI mapping. A VPO engine should expose stable, documented control interfaces and tolerate varied hardware rather than assume a single proprietary console.

**GrandOrgue and ODF tools.** The GrandOrgue project README establishes the open-source, cross-platform sample-player context. GoOdf provides a graphical route to creating and editing organ definitions, including console-panel layout; its README warns that some conversions can rewrite files and discard comments or whitespace. OdfEdit offers a text/tree-based workflow, validation, previews, and conversion capabilities. Taken together, these tools show that organ-definition authoring is a significant product surface: stops, ranks, couplers, combinations, images, panels, tremulants, enclosures, and sample references need inspection and repair. Schwellwerk should treat content authoring, schema validation, migration, and diagnostics as first-class features, with non-destructive edits and explainable warnings.

### Colin Pykett: acoustics, perception, and the limits of straightforward playback

Pykett’s site contains many relevant essays; the following are distinct sources because each addresses a different design question. His conclusions are useful prompts for experiments, not substitutes for measurements in Schwellwerk’s intended hardware and rooms.

**Digital tremulants and rooms.** “Digital tremulants” distinguishes wind-pressure effects from a simple pitch or amplitude oscillator. “Tremulants and rooms” argues that reverberation can make small frequency modulation perceptible by overlapping old and new frequencies, while amplitude modulation may be audible even without a room. This cautions against evaluating a tremulant only on headphones or in an anechoic render, and against expecting a wet recording’s tremulant to behave identically in a different room.

**Noise, bit depth, and sample preparation.** “Noise and bit depth” discusses the large dynamic range between quiet pipes and the loudest registers and the further headroom needed for harmonics. It warns that blower noise and denoising artifacts accumulate across simultaneous voices. The article advocates targeted filtering and noise reduction rather than assuming that nominal bit depth alone guarantees a clean result. Palo’s workflow independently corroborates the practical concern about accumulated noise.

**Creating sample sets and sparse sampling.** “Creating sample sets for digital organs” explores alternatives to recording every note, including identifying harmonics, interpolating their amplitudes, and synthesizing missing pitches while adding selected transients and variation. The central caution is that simple keygroup stretching repeats timbre and attack in a way listeners can detect. Sparse sampling may reduce capture burden, but its value depends on preserving note-specific speech and avoiding repeated, identical chiff.

**Wet/dry recording and double ambience.** “Wet and dry” and “Double ambience” address the fact that room response is part of a recording, not merely a release tail. A sample set captured in one space and played in another effectively combines two spaces; phase interference and frequency-response changes can vary substantially with position. Pykett argues that electronic mixing of many pipes through a shared loudspeaker path can create interactions absent from the acoustic mixing of separate pipes in an organ. This is a strong rationale for flexible perspectives, spatial output, and room-aware auditioning, while recognizing that the exact perceptual impact depends on the room and playback system.

**Physical modeling and the flue pipe.** “Physical modelling” and “Complete physical modelling” argue that pipes are comparatively tractable sound sources: they play fixed pitches with stable wind supply, so sampled or additive methods already capture much of their sound. The difficult residuals are speech variation, wind interaction, acoustic coupling, keying transients, and release behavior. The flue-pipe essay describes the pipe as a coupled generator and resonator and emphasizes how voicing and chest conditions affect attack. This suggests a hybrid route: retain measured spectra and transients, but model selected shared states (wind, coupling, action) that explain coordinated variation across pipes.

**Audio channels and loudspeakers.** “Number of audio channels for digital organs” focuses on intermodulation distortion, particularly in loudspeakers, and proposes distributing notes among independent channels so that consonant intervals do not share a channel. The article explores trade-offs between channel count and masking. The exact benefit will depend on loudspeaker linearity, crossover, room, and level; nevertheless it highlights that the playback system can become the limiting distortion stage even when the samples are pristine. Schwellwerk should support flexible routing and make channel allocation testable.

**Equalization.** “Audio equalization for digital organs” observes that sample sets are recorded and voiced under differing conditions but are often played through one arbitrary speaker system. Room placement, speaker response, hearing differences, and external effects can all alter the result. EQ is presented as a practical corrective, not as a replacement for good capture. This argues for transparent per-organ and global EQ, with documented signal flow and bypass, rather than hidden “enhancement.”

**Swell boxes and pedals.** The two-part swell-box series separates acoustic behavior from shutter mechanisms. Part one reports that a closed box behaves broadly as a frequency-dependent attenuation, often reducing treble more than bass; part two surveys mechanical and powered shutter systems and the challenge of reproducing their response and feel. Together with Palo’s measurements, it argues against treating expression as a scalar gain control. A useful digital model needs both calibrated tonal change and a responsive control curve.

**Organ families and musical identity.** “Reed pipes” and “Reed pipe tones” discuss reed excitation, resonator behavior, and the way formants or missing fundamentals shape perceived tone. “Mixture stops” explains how rank composition and breaks converge toward practical treble pipe sizes, while “Undulating stops” covers beating, tuning direction, and rate across compass. These essays remind a sound engine that stop identity is not a label plus pitch: it includes spectral balance, tuning relationships, and behavior across the keyboard.

**Other practical essays.** “Digital organs today” and “Choosing a virtual pipe organ” survey sampling, synthesis, polyphony, hardware, and user choices; “Digital organs using off-the-shelf technology” recounts the accessibility enabled by commodity computers and sound hardware. “Prog Organ” describes direct console scanning and relay-style control mapping, while “Simple console virtual pipe organ” addresses inexpensive, transportable furniture. These are useful historical and usability references: latency and console construction are part of instrument feel, and an accessible path into VPOs can matter as much as another feature in the synthesis core.

## Cross-cutting themes

1. **The source recording is a design decision.** Microphone distance, room contribution, number of perspectives, noise, and phase coherence place limits on later processing. The flexibility of a dry or multi-perspective set is valuable, but “dry” is a production achievement, not merely a post-processing preset.
2. **Noise must be evaluated under polyphony.** A noise floor that seems benign on an isolated note can become an audible wash when many stops and release tails overlap. Denoising must be conservative and auditioned in context.
3. **Attack, release, and variation carry identity.** Repeated loops, copied transients, abrupt keygroup boundaries, and generic note-off envelopes undermine realism. Multiple attacks/releases or controlled variation can help, at a real storage and implementation cost.
4. **Real organ controls are multidimensional.** A swell enclosure changes spectrum as well as level; tremulants can affect pitch, amplitude, and timbre; wind and coupling link notes. Models should be calibrated and controllable, with sensible simplified fallbacks.
5. **Playback is part of the instrument.** Loudspeaker distortion, channel summing, room response, latency, and speaker placement influence the outcome. Testing only rendered files or headphones misses important failure modes.
6. **Resource use and authoring are usability.** Streaming, portable hardware, clear MIDI mapping, robust organ-definition tools, and safe migration determine whether users can actually play and build with the engine.
7. **Authenticity can conflict with convenience.** Captured tuning imperfections and room sound may be desirable, but users also need temperament selection, deterministic tuning, adjustable ambience, and predictable behavior. These should be explicit choices rather than opaque defaults.

## Implications for Schwellwerk

- Build a **hybrid voice architecture**: high-quality sample playback should remain the reliable foundation, while optional stateful models add wind sag, coupling, tremulant character, and enclosure response where evidence supports them.
- Keep **source and interpretation separate**. Preserve original recordings and pitch metadata; represent rank harmonic identity, temperament, user tuning, and intentional variation as separate layers. Provide a deterministic tuning/calibration mode.
- Make **capture and processing inspectable**. Offer non-destructive segmentation, phase-aware loop/release auditioning, noise-profile comparison, and whole-registration noise checks. Let users compare processed audio directly with the source.
- Support **multiple spatial strategies**: dry sources plus convolution or algorithmic room response, captured-room sets, and multi-perspective routing. Explain that late reverb controls cannot remove room coloration already baked into samples.
- Model **expression as timbral behavior**, not gain alone. Let enclosures have measured or user-shaped frequency-dependent curves and response timing; make calibration tools available instead of imposing one universal filter.
- Engineer **streaming and graceful resource trade-offs** from the beginning. Users should see memory, storage bandwidth, CPU, voice count, and latency implications, with preload/streaming options and no surprise failure at organ load.
- Treat **audio routing and output quality** as core capabilities: per-rank or per-note routing, channel assignment, low-distortion output, and practical setup checks. Validate under dense registrations and real loudspeakers.
- Invest in **content tools and console interoperability**. Provide a safe organ-definition editor/validator, migration diagnostics, accessible MIDI learn, stable external APIs, and hardware-neutral control mappings.
- Benchmark claims perceptually and technically. Reproduce the source authors’ useful experiments—swell spectra at shutter positions, noise accumulation under polyphony, tremulant evaluation in dry/wet rooms, and dense-chord output distortion—across several sample sets and playback configurations.

## Sources

### Lars Palo

- Lars virtual pipe organ site — http://familjenpalo.se/vpo/
- Creating samplesets for GrandOrgue — http://familjenpalo.se/vpo/sampleset-creation/
- Recording samples — http://familjenpalo.se/vpo/recording-samples/
- Noise reduction — http://familjenpalo.se/vpo/noisereduction/
- Cutting in preparation for noise reduction — http://familjenpalo.se/vpo/octave-cutting/
- Individual note cutting — http://familjenpalo.se/vpo/individualnotecutting/
- Tuning — http://familjenpalo.se/vpo/tuning/
- Swellbox modeling — http://familjenpalo.se/vpo/swellbox-modeling/
- Swell box model comparison — http://familjenpalo.se/vpo/swell-box-model-comparison/
- IR recordings — http://familjenpalo.se/vpo/ir-recordings/
- Computer & software — http://familjenpalo.se/vpo/computer/
- About my samplesets — http://familjenpalo.se/vpo/about-my-samplesets/

### Sonus Paradisi / Jiri Zurek

- Project — https://www.sonusparadisi.cz/en/project.html
- Sampling process — https://www.sonusparadisi.cz/en/features-51/samplingprocess.html
- From samples to model — https://www.sonusparadisi.cz/en/features-51/from-samples-to-model.html
- Playing model — https://www.sonusparadisi.cz/en/features-51/playingmodel.html
- Sonus Paradisi blog — https://www.sonusparadisi.cz/en/blog.html

### Other VPO builders, users, and tools

- Piotr Grabowski, information and FAQ — https://piotrgrabowski.pl/info/
- Rusty Pipes project writeup — https://playspoon.com/2026-01-07/
- Rusty Pipes source and README — https://github.com/dividebysandwich/rusty-pipes
- OpenPipes — https://www.openpipes.org/
- What is a VPO? — https://www.openpipes.org/what-is-a-vpo
- OpenPipes software — https://www.openpipes.org/software/
- PIPE 2C hardware — https://www.openpipes.org/hardware/current/
- OpenPipes console plans — https://www.openpipes.org/console-plans/
- Masterpiece — https://www.openpipes.org/masterpiece/
- GrandOrgue — https://github.com/GrandOrgue/grandorgue
- GoOdf — https://github.com/GrandOrgue/GoOdf
- OdfEdit — https://github.com/GrandOrgue/OdfEdit

### Colin Pykett

- Digital tremulants — https://colinpykett.org.uk/digitaltrems.htm
- Tremulants and rooms — https://colinpykett.org.uk/tremsandrooms.htm
- Noise and bit depth in virtual pipe organs — https://colinpykett.org.uk/noisebitdepthvpo.htm
- Creating sample sets for digital organs — https://colinpykett.org.uk/creating-sample-sets-for-digital-organs.htm
- Wet and dry — https://colinpykett.org.uk/wetdry.htm
- Physical modelling — https://colinpykett.org.uk/physmod.htm
- Complete physical modelling — https://colinpykett.org.uk/complete-physical-modelling.htm
- Number of audio channels for digital organs — https://colinpykett.org.uk/number-of-audio-channels-for-digital-organs.htm
- Double ambience — https://colinpykett.org.uk/double-ambience-sampled-sound.htm
- Audio equalization for digital organs — https://colinpykett.org.uk/audio-equalization-for-digital-organs.htm
- Digital organs today — https://colinpykett.org.uk/digitalorganstoday.htm
- Digital organs using off-the-shelf technology — https://colinpykett.org.uk/digital_organs_using_ots_technology.htm
- Choosing a virtual pipe organ — https://colinpykett.org.uk/choosing-a-virtual-pipe-organ.htm
- Swell boxes and swell pedals, part 1 — https://colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm
- Swell boxes and swell pedals, part 2 — https://colinpykett.org.uk/swell-boxes-and-swell-pedals-part2.htm
- Scaling synthetic sample sets — https://colinpykett.org.uk/scaling-synthetic-sample-sets.htm
- Voicing electronic organs — https://colinpykett.org.uk/voicing_electronic_organs.htm
- How the flue pipe speaks — https://colinpykett.org.uk/how_the_flue_pipe_speaks.htm
- Prog Organ — https://colinpykett.org.uk/prog_organ.htm
- Simple console virtual pipe organ — https://colinpykett.org.uk/simple-console-virtual-pipe-organ.htm
- Reed pipes — https://colinpykett.org.uk/reedpipe.htm
- Reed pipe tones — https://colinpykett.org.uk/reedpipetones.htm
- Mixture stops on the organ — https://colinpykett.org.uk/mixture-stops-on-the-organ.htm
- Undulating stops in the pipe organ — https://colinpykett.org.uk/undulating-stops-in-the-pipe-organ.htm
