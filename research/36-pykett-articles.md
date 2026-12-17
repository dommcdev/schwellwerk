# Colin Pykett: research notes for Schwellwerk

**Source:** Colin Pykett’s personal site, [Completed Work](http://www.colinpykett.org.uk/completed_work.htm), checked 16 December 2026. Article links below are direct links from the site’s summaries/index. I read the index and article text available over HTTP; the summaries/abstracts are particularly useful for scope and headline results. Pykett’s interpretations are identified as his own, not treated as universal consensus. “Numerical evidence” below is included only where I could confirm a value in the retrieved article text.

## Main takeaways

1. Pipe sound is a coupled, time-varying physical process: jet, resonator, and surrounding air interact. Modeling only a static harmonic spectrum omits important causes of tone and response.
2. Real pipe timbres vary note by note; simplistic keygroup stretching creates repeated spectra and abrupt timbral changes. Pykett’s trendline and sparse-data work suggests practical ways to interpolate while preserving note-specific identity.
3. Attacks matter. Mechanical action can produce measurable transient differences; sparse-data synthesis should explicitly model attacks rather than paste on a generic envelope.
4. Tremulants are especially difficult to synthesize: wind modulation is converted by turbulence into irregular, pipe-specific AM/FM. Pykett argues that deep/fast effects are best captured by samples, while shallow effects can be approximated.
5. Room acoustics cannot be treated as a neutral playback layer. Wet samples played in another room introduce “double ambience”; tremulant perception may change or even disappear with room conditions.
6. Useful numerical anchors found in the articles include a Haskell-pipe second-harmonic increase of **at least 10 dB** relative to the fundamental in a reported Gamba experiment, frequency prediction within **2%**, and a four-parameter steady-state timbre model. These are specific reported results, not engine-wide guarantees.

## Twenty articles

### 1. Tremulant Simulation in Digital Organs
[Direct article](http://www.colinpykett.org.uk/digitaltrems.htm)

Pykett compares sampled sound, additive synthesis, and physical modeling. His central argument is that a smooth periodic wind-pressure variation does not produce equally smooth sound modulation: turbulence yields complex, unpredictable, pipe-specific amplitude and frequency modulation that changes from beat to beat. He concludes shallow/gentle tremulants are amenable to any synthesis method, while fast/deep effects are best captured by recordings of tremulated pipes. This is Pykett’s technical judgment; it is not a claim that all sampled playback reproduces them perfectly.

**Engine implication / experiment:** expose tremulant depth and speed independently; compare simple periodic AM/FM against recorded tremulant samples. Measure modulation spectra over several cycles and several pipes, not merely one global LFO. Test whether per-rank/per-pipe variation improves blind identification.

### 2. The Physical Modelling of Organ Flue Pipes — a Complete Picture
[Direct article](http://www.colinpykett.org.uk/complete-physical-modelling.htm)

The article frames a flue-pipe model as three linked processes: jet oscillation at the mouth, resonance in the pipe body, and sound radiation into the surrounding atmosphere. Pykett emphasizes approximation: aerodynamics are difficult, some processes are incompletely understood, and real-time constraints limit model complexity. He argues that a specific instrument may be better represented by samples, since recordings avoid some parameter/model errors.

**Implication:** use a physical model where controllability, interpolation, or expressive response matters; do not assume “physical” automatically means perceptually closer. Validate against real pipe recordings and a sampled baseline.

### 3. Touch Sensitivity and Transient Effects in Mechanical Action Organs
[Direct article](http://www.colinpykett.org.uk/touchsens.htm)

Pykett challenges both unmeasured claims about mechanical-action expressivity and dismissals of it. The article’s stated aim is to identify attack/transient effects and demonstrate that some are measurable and potentially listener-significant. It distinguishes performer feel from acoustic consequences, an important distinction for a virtual instrument.

**Implication / experiment:** correlate key velocity, key travel/rate, and note-on timing with attack waveform and pitch/spectral evolution. Preserve a deterministic baseline, then test whether measured touch-dependent variation improves phrasing in level-matched listening.

### 4. Wet or Dry Sampling for Digital Organs?
[Direct article](http://www.colinpykett.org.uk/wetdry.htm)

Pykett treats wet (room ambience included) and dry (ambience excluded) sampling as context-dependent alternatives, considering reverberation, room coloration, phase interference, microphone/listener differences, artificial reverb, polyphony, memory, and note-release alignment. He explicitly finds no universal winner: the suitable choice depends on the application.

**Implication:** support a genuinely dry/reverb-light option as well as wet sets; document capture room and microphone position. Test each in both matching and mismatched playback rooms, with room response controlled separately from pipe sound.

### 5. The Interaction of Tremulants with Room Acoustics
[Direct article](http://www.colinpykett.org.uk/tremsandrooms.htm)

Pykett reports controlled demonstrations where room ambience changes the subjective effect of a tremulant; in some circumstances the perception of certain tremulant types can vanish. He identifies particular relevance to sampled theatre organs played in a different room from the recording room. This is a perceptual result in the described circumstances, not a numeric universal threshold.

**Implication / experiment:** test tremulant perception across dry, reverberant, and early-reflection-heavy impulse responses. Compare AM-only, FM-only, and combined modulation; include listener judgments, not just modulation depth measurements.

### 6. The Physics of Organ Blowing
[Direct article](http://www.colinpykett.org.uk/physics-of-organ-blowing.htm)

The article addresses bellows, human-powered blowing, pressure, flow, and historical claims. Pykett notes that claims of human-powered pressures above **20 inches of water (508 mm)** sound remarkable against the roughly **3 inches** common in many church organs, and argues that bellows physics is needed to assess them. These figures are contextual examples in the article’s framing, not a recommended Schwellwerk operating range.

**Implication:** separate wind pressure from airflow capacity and regulator response. Test whether load-dependent pitch/level changes and pressure recovery are needed, but obtain instrument-specific evidence before selecting parameter ranges.

### 7. The Acoustic Radiation Field of Organ Pipes
[Direct article](http://www.colinpykett.org.uk/acoustic-radiation-field-of-organ-pipe.htm)

Pykett presents the pipe as coupled not only internally (jet and resonator) but also to the atmosphere. Near-field air stores and returns energy; radiation efficiency varies by frequency and affects the balance of low and high harmonics. He characterizes pipes as inefficient radiators and proposes a “triply-coupled” picture: jet, resonator, atmosphere.

**Implication:** microphone position and room response can change measured spectra. Build a measurement protocol with fixed geometry and do not equate a single recorded spectrum to an intrinsic pipe spectrum.

### 8. The Effect of Organ Pipe Scales on their Harmonic Spectra
[Direct article](http://www.colinpykett.org.uk/effect-of-organ-pipe-scale-on-harmonic-spectra.htm)

The problem: individual harmonic amplitudes scatter substantially, vary with listening position, and are unwieldy to compare directly. Pykett proposes two linear trendlines to summarize many spectra, represented by three values: intersection point and two slopes. In his account these are more robust to random harmonic/room perturbations than individual partial amplitudes. He applies the method to a diapason rank whose diameters follow a Töpfer-type progression, halving at every sixteenth pipe.

**Implication / experiment:** compare trendline descriptors with raw harmonic vectors for interpolation across a rank. Assess held-out notes and multiple microphone positions; treat the proposed robustness as a hypothesis to validate on our own data.

### 9. The Tonal Structure of Organ Principal Stops
[Direct article](http://www.colinpykett.org.uk/principals1.htm)

Pykett surveys principal timbres across traditions and relates differences to harmonic structure, including historical and specially treated variants. His framing cautions against treating “principal” or “diapason” as one national/tonal archetype.

**Implication:** stop-family labels should not dictate a fixed spectrum. Store measured rank-specific characteristics and let scaling/voicing parameters vary by instrument and compass.

### 10. The Tonal Structure of Organ String Stops
[Direct article](http://www.colinpykett.org.uk/tonal-structure-of-organ-strings.htm)

Pykett argues that string-toned pipes can have many harmonics, sometimes more than a keen reed, but their harmonic generation differs from bowed strings. He describes the flue jet as a pulse generator whose effective mark-space ratio can be changed by voicing. Narrow scale reduces low-frequency radiation, which can make early radiated harmonics rise before falling. He gives detailed attention to nicking and its turbulence effects.

**Implication:** avoid synthesizing “string” as just a brighter principal or a bowed-string sample. Test spectral envelope, attack noise, and radiation/scale effects together.

### 11. The Tonal Structure of Organ Reed Stops
[Direct article](http://www.colinpykett.org.uk/reedpipetones.htm)

The article distinguishes conical and cylindrical resonators and discusses half-length resonators, including the possibility that a reed can remain perceptually convincing with a weak or absent fundamental. Pykett reports a Wurlitzer Vox Humana formant that stays relatively constant over **four octaves centered on middle C**, lying between a child singer’s second formant and the adult male “singer’s formant.” He suggests this may contribute to perceived vocal resemblance, while acknowledging that the resemblance is subjective.

**Implication:** assess reed identity from formants and harmonic relationships, not only fundamental strength. Validate the four-octave observation against source recordings before generalizing.

### 12. End Corrections, Natural Frequencies, Tone Colour and Physical Modelling
[Direct article](http://www.colinpykett.org.uk/end-correction-natural-frequency-timbre-physical-modelling-organ-pipe.htm)

Pykett distinguishes a pipe’s natural resonant frequencies from the integer-multiple harmonics of its sustained sound. In his account, each natural frequency has its own end correction, making these resonances mutually anharmonic; their relationship to the forced harmonics influences tone colour. He describes an experimental method for revealing natural frequencies and reports results that do not support some commonly repeated assumptions, including a proposed linear frequency dependence of end correction.

**Implication:** do not tune a pipe model by imposing a single end-correction value on all modes. Compare predicted modal frequencies with measured impulse/ring-down or swept-response data.

### 13. Creating Sample Sets for Digital Organs from Sparse Data
[Direct article](http://www.colinpykett.org.uk/creating-sample-sets-for-digital-organs.htm)

Pykett criticizes conventional keygroup stretching because notes within a group repeat timbre and then change abruptly at group boundaries. His alternative uses available samples directly and interpolates reference spectra to synthesize missing notes additively; attack transients are analyzed and incorporated separately. He describes tooling for harmonic identification, interpolation, synthesis, loop-point calculation, and transient generation.

**Implication:** a hybrid pipeline can use recordings as anchors and synthesize intermediate notes. Evaluate spectral smoothness across keys and attack naturalness separately; avoid simple pitch-shifted keygroups as the only coverage strategy.

### 14. A Technique for Simplifying Parameter Estimation in Synthesised Organ Pipe Sounds
[Direct article](http://www.colinpykett.org.uk/parameter-estimation-in-synthesising-pipe-organ-sounds.htm)

Pykett describes a steady-state timbre representation using **four parameters**, contrasting it with traditional models whose lists may reach **50 or more**. He presents this as a way to make voicing more intuitive and reduce parameter overload across many stops and notes. The four-parameter claim applies to his sustain-timbre method, not the complete time-varying behavior of an organ pipe.

**Implication:** use compact, interpretable controls for sustained tone, but retain separate attack/release, modulation, and wind parameters. Compare the compact model against full spectral fitting on held-out pipes.

### 15. Double Ambience — the Achilles Heel of Sampled Sound Synthesis
[Direct article](http://www.colinpykett.org.uk/double-ambience-sampled-sound.htm)

Pykett describes “double ambience”: recordings carry the capture room’s response, then playback adds the listening room’s response. His article argues that room effects can strongly perturb harmonic amplitudes over small spatial changes, so the second room can color an already colored signal. He supplies audio examples; his broader claim that this helps explain why some listeners identify sampled organs is an interpretation, not an established universal perceptual law.

**Implication:** make wetness an explicit design choice. Test wet recordings with convolution/reverb and dry recordings with the same reverb, in both the original and a different room; do level-matched blind comparisons.

### 16. Waveforms and Spectra — or — Amplitude and Phase
[Direct article](http://www.colinpykett.org.uk/waveforms-and-spectra.htm)

Pykett explains that waveform shape is the sum of harmonics with both amplitude and phase. For steady-state timbre, he argues auditory perception is relatively insensitive to harmonic phase, so phase can be adjusted to reduce crest factor without changing perceived tone colour. He also notes that discarding phase can permit half-length FFT analysis in relevant applications.

**Implication:** phase optimization may improve headroom, but test attacks and transients separately: the article’s argument concerns sustained tones and should not be generalized blindly to time-varying signals. Verify peak, RMS, clipping margin, and level-matched listening.

### 17. Digital Organs Today
[Direct article](http://www.colinpykett.org.uk/digitalorganstoday.htm)

Pykett compares sampled sound, additive synthesis, physical modeling, virtual pipe organs, sample count, polyphony, and loudspeakers. The article is a comparative overview rather than a finding that one technique always wins. It emphasizes practical system issues alongside synthesis method.

**Implication:** benchmark the whole playback chain—CPU/polyphony, memory, audio output, and loudspeakers—not just isolated synthesis quality. Keep method comparisons under comparable room, level, and latency conditions.

### 18. Experiments on a Haskell Organ Pipe
[Direct article](http://www.colinpykett.org.uk/experiments-on-a-haskell-organ-pipe.htm)

Pykett reports a Gamba pipe experiment in which Haskelling raised the second harmonic’s SPL by **at least 10 dB relative to the fundamental**. He also reports that the Haskell pipe’s fundamental can be predicted to **better than 2%** of its measured value. These quantitative results support his proposed mechanism in that experiment; they are not generic pipe-model accuracy figures.

**Implication:** a modified resonator can create large, structured spectral changes without simply scaling the fundamental. Use this as a validation case for any model of coupled/compound pipe structures.

### 19. Helpers and Haskells
[Direct article](http://www.colinpykett.org.uk/helpers-and-haskells.htm)

Pykett compares the stopped-pipe-plus-helper technique with the Haskell arrangement for obtaining suboctave tones. A stopped pipe contributes mainly odd harmonics; a separate open helper can supply even harmonics and offers independent voicing control. A Haskell pipe produces both odd and even harmonics but shares a mouth, which Pykett says constrains voicing flexibility. He describes the mechanism as a transit-time oscillator with phase relationships between traveling waves.

**Implication:** represent derived tones as a sum of independently controllable sources where that matches the construction; do not assume octave-down pitch shifting captures the resulting spectrum or articulation.

### 20. The Physics of Free Reeds
[Direct article](http://www.colinpykett.org.uk/physics-of-free-reed-wind-instruments.htm)

Pykett describes the free reed as a negative-resistance oscillator driven by pressure, Bernoulli forces, and airflow/tongue inertia. He relates changing air-pulse shapes to harmonic content, and explains how resonant cavities can bend pitch despite the reed’s relative frequency stability. For organ free reeds, he treats the boot as a Helmholtz resonator and reed assembly as its tuned port. A reported waveform contains a high-frequency burst near **12.5 kHz**, tentatively attributed to transient higher tongue modes; that attribution is explicitly conjectural.

**Implication:** model reed source and resonator as coupled; test whether a fixed reed waveform plus resonator is sufficient. The 12.5 kHz feature is a candidate to inspect in recordings, not a universal parameter.

## Schwellwerk experiments to prioritize

1. **Capture and reference protocol:** for each test pipe, record repeated attacks and sustains at fixed microphone geometry, wind condition, sample rate, and gain. Also capture multiple spatial positions to quantify room/near-field variation.
2. **Attack/touch study:** vary key actuation speed and wind/load; align note-ons and compare attack envelope, pitch trajectory, harmonic evolution, and noise. Blind-test whether effects are audible.
3. **Sparse-note synthesis:** compare keygroup stretching, spectral interpolation/trendline interpolation, and four-parameter sustain fitting on held-out notes. Score spectral error, smoothness across key boundaries, and listening preference; evaluate attacks independently.
4. **Room and wet/dry study:** convolve dry samples and compare with wet recordings in matched and mismatched rooms. Track spatial variation in partial amplitudes and tremulant perceptibility.
5. **Tremulant study:** collect several cycles from multiple pipes; estimate per-pipe AM/FM and cycle-to-cycle variation. Compare periodic LFO, randomized modulation, and actual tremulated samples, especially at shallow versus deep settings.
6. **Wind model study:** use instrument-specific pressure/load data if available. Test isolated notes and chords for level, pitch, spectrum, and recovery under changing load; avoid choosing pressure figures from historical examples as defaults.
7. **Model falsification:** compare the simplest viable model against measured samples. Add jet/resonator/radiation complexity only when it improves held-out acoustic or perceptual results.

## Notes on evidential status and limits

- Pykett often distinguishes measured spectra, experiments, physical explanations, and subjective judgments; preserve those distinctions in implementation notes.
- Quantities reported above are the numerical evidence I could verify from the retrieved article text. They should be checked against the full figures/tables and their experimental conditions before being used as acceptance criteria.
- “At least 10 dB,” “better than 2%,” “four octaves,” “four parameters,” “50 or more,” and “about 12.5 kHz” are article-specific claims, not Schwellwerk measurements.
- The author’s conclusions are valuable hypotheses and engineering guidance, not a substitute for reproducing experiments on our own reference instruments and recordings.
