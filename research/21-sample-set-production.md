# Organ Sample Set Production

## Summary

Producing a high-fidelity virtual pipe organ (VPO) sample set is one of the most labor-intensive, acoustically unforgiving workflows in audio engineering. Unlike orchestral or piano libraries—where a handful of velocity layers across a single soundboard suffice—a large historic pipe organ comprises 2,000 to 6,000+ physically distinct pipes distributed across multiple spatial divisions, windchests, cases, and enclosures, coupled intimately to a reverberant church or cathedral. Modern commercial and community sample sets (built primarily for Hauptwerk, GrandOrgue, and Sweelinq) rely on chromatic, pipe-by-pipe multi-night location recordings captured at 24-bit/48–96 kHz (or 32-bit float) across 2 to 8+ synchronized microphone channels, with 4–11 second sustain captures, 3–4 duration-tiered release tails, multiple randomized sustain loops, optional separately recorded tremulant ranks, and mechanical action noises [1][2][16][26][34].

Across the industry—from Jiří Žůrek’s Sonus Paradisi and Piotr Grabowski to OrganArt Media, Prospectum, Lavender Audio, Inspired Acoustics, Voxus, Milan Digital Audio, Augustine’s Virtual Organs, Sygsoft/Sweelinq, and open-source pioneers like Lars Palo and Joseph Basquin—production workflows converge on a shared foundation of RIFF WAV audio with embedded `smpl` (loop + pitch) and `cue ` (release marker) metadata, spectral de-noising to prevent additive noise buildup across hundreds of simultaneous voices, and non-destructive pitch tagging to enable retuning [2][18][20][23]. Yet this mature craft also reveals the structural ceilings of pure sampling: a sample set is a static acoustic photograph frozen in one temperament, one temperature/humidity state, one steady wind pressure, and one microphone/room geometry. Multi-rank mixtures cannot be retuned internally, swell boxes cannot be faithfully reproduced with static low-pass filters, wet/surround captures break down in reverberant rooms, and conventional close-miked "dry" captures sound rough and unconvincing on principals and trumpets [3][4][5][21].

For Schwellwerk, surpassing Hauptwerk and GrandOrgue by 10× requires rethinking both the **playback consumption of legacy sets** and a **next-generation open capture and packaging standard**. Schwellwerk should support existing open WAV/WavPack + `smpl`/`cue ` archives while introducing a modern chunked, streamable, lossless-compressed container format (`.sworg`) paired with a hybrid capture specification: phase-coherent multi-perspective and ambisonic/directional metadata, separately captured or spectrally decomposed direct/early/diffuse components, per-angle measured swell-box transfer functions, multi-pressure wind-sensitivity calibration probes, and an open automated capture-and-QA pipeline.

---

## Detailed findings

### 1. Field Capture Logistics, Environment, and Signal Chain

#### Nocturnal Recording Windows and Environmental Hazards
Recording a pipe organ on location is fundamentally a battle against the acoustic noise floor. Because a virtual organ layers dozens or hundreds of individual pipe recordings simultaneously during polyphonic playing, any extrinsic noise present in each sample accumulates additively—raising the perceived floor dramatically during full-organ registrations [2][18]. Consequently, professional producers conduct almost all sampling sessions **at night**, when road traffic, aircraft, rail lines, pedestrian activity, church bells, and building activity drop to a minimum [1].

Jiří Žůrek (Sonus Paradisi) notes that sampling a major instrument takes **several consecutive nights and frequently extends beyond one full week**, with *"rain, wind, distant trains, sirens, and even mating pigeons on the roof"* acting as constant enemies of usable takes and schedule progress [1]. Even inside an empty sanctuary at 2:00 AM, HVAC equipment, refrigerators, lighting ballasts, clocks, and thermal creaking of wooden pews or organ casework can ruin a 10-second reverb tail.

#### Thermal Stability and Differential Pitch Drift
A critical, under-documented logistical hazard of multi-night organ sampling is **temperature-induced pitch drift**. Because flue pipe pitch scales directly with the speed of sound in air ($c \propto \sqrt{T}$), flue ranks shift by roughly **3 cents per °C** (approximately 2 cents per °F). Reed pipes (Trumpets, Oboes, Posaunes), whose fundamental pitch is governed primarily by the mechanical elasticity and length of a vibrating brass tongue coupled to a resonator, drift far less with temperature than flues. When sanctuary temperatures drop overnight—especially in unheated historic European churches or when HVAC is turned off for silence—flues go flat relative to reeds, and pipes in upper windchests (where warm air stratifies) drift differently from lower divisions.

If consecutive stops or perspectives are recorded across multiple nights at different temperatures, a sample set can suffer from severe rank-to-rank detuning or mismatched pitches between dry and wet takes if perspectives are not captured simultaneously. Best practice therefore demands:
1. Capturing all microphone perspectives **simultaneously** in a single multi-track pass per pipe.
2. Turning off HVAC during active recording while avoiding large thermal swings between sessions.
3. Having an organ builder/tuner touch up reeds and critical ranks prior to the recording week, while documenting ambient temperature and reference pitch (e.g., OrganArt Media’s Steinkirchen Schnitger recorded at $a^1 = 483\text{ Hz}$ at $16^\circ\text{C}$ [27]; Prospectum’s Anloo at $a^1 = 469\text{ Hz}$ [29] and Neckarsulm at $a^1 = 431\text{ Hz}$ [28]).

#### Key Triggering: Manual vs. Automated MIDI/Electromechanical Rigs
Recording every pipe of a 50- to 85-stop organ across multiple releases and tremulant states easily requires **10,000 to 30,000+ discrete note events** (Milan Digital Audio’s modest 18/22-stop St. Eucaire Cavaillé-Coll alone contains nearly 10,000 audio samples [34]). Producers use two triggering methods:
- **Human key actuation:** Standard on pure mechanical tracker organs where console modifications are impossible or forbidden on historic monuments. The organist or assistant walks chromatically from lowest note to highest note stop by stop, timing sustain lengths and inter-note silence manually [16]. On tracker actions, a skilled player can also intentionally execute slow vs. fast pallet openings for multi-velocity attack capture [16].
- **MIDI / electromechanical actuation:** On modern electric-action instruments with MIDI interfaces—or using non-invasive external electromechanical key-pressing rigs ("organ robots")—producers trigger every note programmatically with millisecond-exact durations for staccato, portato, and long sustains, guaranteeing uniform release timing and drastically accelerating automated slicing in post-production.

#### Blower-Off Recording and Mechanical Noise Isolation
Organ blowers and leaking wind trunks are often the single loudest continuous noise source inside a church. While most productions record with the electric blower running and rely on post-production de-noising, **Prospectum** demonstrated an extreme acoustic alternative on the 1895 Carl Schäfer organ in Frauenkirche Neckarsulm (5 stops): pipe recordings were made **with the electric blower completely switched off**, feeding the pipes solely with quiet laminar wind from the weighted bellows [28]. This eliminated blower rumble at the source and enabled a release with **zero denoising applied**, avoiding any spectral-subtraction loss of tonal detail [28]. On large multi-manual organs, however, blower-off bellows pumping (calcants) is rarely feasible for multi-night chromatic sessions, making low-noise capture and careful spectral de-noising unavoidable.

#### Recording Hardware, Resolution, and Gain Staging
Producers consistently use ultra-transparent classical/measurement-grade front ends with extended sub-bass linearity down to **16–20 Hz** to capture 16' (32.7 Hz) and 32' (16.35 Hz) pedal fundamentals without roll-off [17]:
- **Microphones:** Omnidirectional small-diaphragm condensers are the industry workhorse for organ sampling because pressure transducers lack proximity effect and maintain flat low-frequency response at distance [17]. Commonly documented models and brands include **Schoeps** (e.g., CMC6 series used by Sonus Paradisi, Prospectum, and Lavender Audio [1][30]), **DPA / Brüel & Kjær** (e.g., DPA 4006 [17][30]), **Neumann** (Sygsoft [36]), **AKG**, **Sennheiser**, and **Beyerdynamic** [1]. Matched cardioid pairs (such as Schoeps MK4 or Studio Projects B1 in budget rigs [17]) are used for close/direct XY or ORTF arrays.
- **Preamps, Converters, and Recorders:** **RME**, **Apogee**, **Forssell**, **Digidesign**, and **Focusrite** multichannel preamps/converters are standard in commercial rigs [1]; community/portable rigs include laptop interfaces and field recorders such as the **Zoom F6** (32-bit float / 96 kHz), **Tascam DR-680**, and **M-Audio Microtrack II** [16][17]. Tall stands extending **6+ meters** (e.g., K&M 20811 + 21231 boom) are required to elevate capsules above the average height of the pipe mouths [16][17].
- **Capture Format and Gain Staging:** Commercial houses almost universally capture raw audio at **24-bit / 96 kHz** (Sonus Paradisi [1], Sygsoft) or **32-bit float / 96 kHz** (modern field recorders like Lars Palo’s Zoom F6 [16]), even when final delivery is downsampled to 24-bit / 48 kHz. Lars Palo documents setting fixed preamp gain by finding the single loudest pipe in the loudest stop and aiming for approximately **−3 dBFS** peak headroom without engaging microphone pads or high-pass filters [16]. Crucially, a **long uninterrupted segment of room silence / blower ambient noise** is recorded inside every take—and re-recorded whenever microphones move—to supply clean noise profiles for spectral de-noising [16].

---

### 2. Per-Pipe Capture Protocol: Attacks, Sustain, Releases, and Mechanicals

#### Chromatic Sampling vs. Pitch Stretching
Best practice across all professional producers is **100% chromatic pipe-by-pipe sampling**: every speaking pipe of every rank is recorded individually so that its unique scaling, harmonic development, mouth chiff, slight pitch irregularity, and spatial position on the windchest are preserved [1][16].

When time or access constraints force sparse sampling (pitch-stretching one recorded pipe across neighbors), Lars Palo highlights a critical organ-specific rule: **respect the C/C# windchest plantation** [16]. Because traditional organ windchests alternate pipes on the left (C-side) and right (C#-side) of the case, naive stretching collapses or scrambles the stereo image. Sampling 4 notes per octave in a C/C# layout requires choosing **D** (stretched to C, E), **G#** (to F#, A#), **D#** (to C#, F), and **A** (to G, B) so that every stretched note originates from the correct physical side of the case [16]. Similarly, producers occasionally synthesize unrecorded compass extensions (e.g., extending 56-note manuals to 61 notes or deriving a 32' Posaune from a 16' Posaune, as Piotr Grabowski notes for Friesach and Erfurt [25]).

#### Sustain Duration and Inter-Note Silence
Each pipe must be held long enough to pass through its initial speech transient (chiff / wind stabilization), establish steady-state tone, and provide enough raw waveform length to construct **multiple long, non-repeating sustain loops**:
- **Minimum practical duration:** **4 seconds** of fully developed steady state, with modern sets routinely recording **6 to 8 seconds** [16].
- **Commercial flagship standard:** Sonus Paradisi records **6–11 seconds per pipe** [1].
- **Compound stops and beating ranks:** Multi-rank mixtures, cornets, and undulating stops (Voix Céleste, Unda Maris, Piffaro) exhibit slow amplitude and phase beating between slightly mistuned pipes sounding simultaneously. On the Rotterdam Laurenskerk Marcussen organ, Žůrek reports that only **very long samples of 9–11 seconds** are usable for clean looping of beating choruses and high-rank mixtures [15].
- **Inter-note silence:** Between consecutive pipes, the player must wait until the room’s reverberation tail decays completely into the noise floor—typically **at least 2 seconds past the point where decay becomes inaudible at the console**, because high-gain condenser microphones resolve tail energy far below human ear perception near the keydesk [16].

#### Multiple Attacks
Most sample sets capture one primary attack per pipe, but advanced protocols capture **multiple attacks** in three scenarios:
1. **Natural speech variation:** Historic pipes—especially flues with unsteady winding or slow-speaking reeds—do not speak identically on every repetition. Sonus Paradisi records more than one long base sample per pipe where needed to model organic attack variation [1][2].
2. **Tracker key-velocity sensitivity:** On mechanical tracker organs, the speed of finger depression controls how rapidly the pallet opens, directly altering initial chiff and transient harmonic buildup. Both Lars Palo and GrandOrgue’s ODF (`Pipe999AttackVelocity`) explicitly support velocity-layered attack samples for tracker instruments (noting this is physically meaningless on pneumatic or direct-electric actions) [16][23].
3. **Rapid re-articulation (legato / repeated notes):** When a key is re-struck while the pipe’s previous air column or church reverberation is still active, the speech transient differs. GrandOrgue supports `Pipe999MaxTimeSinceLastRelease` (ms) to trigger dedicated re-attack samples during fast note repetitions [23].

#### Multiple Releases (Staccato, Portato, Legato)
A defining breakthrough in VPO realism—pioneered in the Hauptwerk 3/4 era by producers such as OrganArt Media, Sonus Paradisi, and Milan Digital Audio—is **multi-release sampling** [1][27][34]. In a reverberant stone church, the acoustic decay heard after lifting a key depends strongly on how long the pipe spoke:
- A brief **staccato** touch (~100–150 ms) excites primarily direct sound and early reflections before the diffuse reverberant field reaches steady-state energy; its release is crisp and relatively short.
- A **portato / medium** note (~400–500 ms) partially charges the room.
- A **sustained / legato** note (>1–2 s) fully excites the room’s 3- to 8-second diffuse reverberant field.

Playing a full-reverb sustained release after every staccato sixteenth note turns contrapuntal repertoire (e.g., Bach fugues) into acoustic mush. Therefore, modern sets almost universally record **3 to 4 discrete release levels per pipe**:
- **Sonus Paradisi:** 3 or more releases (staccato, medium, long) [1][15].
- **Voxus Virtual Organs:** 3 levels—extended sample, portato, and staccato [32].
- **OrganArt Media & Prospectum:** 3 release levels (short, medium, long) [27][28].
- **Milan Digital Audio (St. Eucaire):** Up to **4 releases per note** [34].
- **Lars Palo / GrandOrgue convention:** One long attack containing the default/infinite release (`rel99999` / `MaxKeyPressTime=-1`), plus a medium/short release (~500 ms hold) and a staccato release (~150 ms hold, stored in subfolders named e.g. `rel00150` indicating the maximum key-hold duration in milliseconds for which that release triggers) [16][19][23].

#### Mechanical, Action, Blower, and Enclosure Captures
To anchor physical immersion, producers separately record:
- **Key/tracker action noises** (key-down thump and key-up clack) and **stop-pull / drawstop / ventil / coupler noises** [1][28][34].
- **Blower and wind-trunk ambient hum** as continuous loopable noise layers with user-adjustable volume [28][34].
- **Physical enclosure states:** While most sets simulate swell boxes via real-time filtering, **OrganArt Media** on its 1687 Arp Schnitger Steinkirchen organ recorded **every Brustwerk rank twice—once with the wooden Brustwerk doors open and once with the doors closed**—capturing the exact physical diffraction and tonal shift with zero filter simulation [27].

---

### 3. Microphone Techniques and Spatial Perspectives

#### The Critical-Distance Dilemma
Pipe organs break textbook single-source recording geometry. As Lars Palo explains, applying **critical distance** ($D_c$, where direct and reverberant energy are equal) is problematic because an organ is a vast 3D array of hundreds of sound sources spanning several meters in width, height, and depth—often split across a main case, pedal towers, enclosed swell boxes, and a balcony *Rückpositiv* [16].
- Placing microphones **too close** causes facade pipes closest to the capsules to dominate unnaturally and exposes harsh, unblended near-field pipe noises (*"as if you put your head few centimeters from the pipes"* [5]).
- Placing microphones **too far** (at standard CD-recording distance in the nave) sacrifices the direct speech clarity and rhythmic "connection" an organist requires for real-time playing [6].

Accordingly, VPO recording distances sit closer than concert-recording distances, elevated above average pipe-mouth height, balancing direct articulation against room bloom [6][16].

#### Stereo Microphone Arrays
Producers select stereo capsule topologies to match each spatial layer’s acoustic role [16]:

| Array Topology | Capsule Pattern | Localization Cue | Primary VPO Application |
| :--- | :--- | :--- | :--- |
| **Spaced Pair (AB)** | Matched Omnidirectional (parallel) | Time-of-arrival differences (ITD) | **Rear / Ambient / Wet nave** layers; flattest sub-bass response down to 16 Hz and widest diffuse envelopment [16][17]. |
| **Coincident (XY, 90°)** | Cardioid | Inter-channel level differences (ILD) | **Close / Direct / Dry** layers; strong phase coherence, minimal comb filtering when summed, rejects rear reverberation [16]. |
| **Near-Coincident (ORTF / Williams *Stereophonic Zoom*)** | Cardioid (e.g., 17 cm spacing, 110° angle for ORTF, or variable spacing/angle from Stereophonic Recording Angle tables) | Combined ITD + ILD | **Main Front / Balanced Wet** perspectives (e.g., Lavender Audio ORTF captures, Lars Palo near-coincident setups); natural stereo width matching the angular span of the organ facade [16][30]. |
| **Ambisonics / HOA & Large Multi-Mic Arrays** | Tetrahedral / spherical multi-capsule arrays + spot pairs (up to 40 channels) | 3D spherical harmonic soundfield | **Inspired Acoustics** spatial captures enabling flexible virtual microphone/perspective rendering [39]. |

#### Multi-Channel Perspective Architectures
Whereas early VPO sets were 2-channel stereo, modern commercial sets record **multiple synchronized stereo pairs** simultaneously at escalating distances from the organ case—allowing the organist to mix listening perspectives in real time or route direct sound to front speakers and room ambience to rear surround speakers [6][16][24]:

1. **4-Channel Surround / Variable Audio Perspective (VAP):** Two stereo pairs (Front + Rear, or Direct + Diffuse). Used by OrganArt Media [27], Voxus [32], Inspired Acoustics (Mannheim, Urakami, Kolozsvár), and Sonus Paradisi’s mid-era sets (e.g., Rotterdam Laurenskerk [15]).
2. **6-Channel Surround (3 × Stereo):** Three distinct spatial zones—e.g., **Front-Direct** (~1.5 m close pipe speech), **Front-Diffuse** (nave/console balanced perspective), and **Rear** (almost pure church acoustics)—championed by Sonus Paradisi [6], Prospectum (*direct / indirect / church* on Neckarsulm V2 [28]), Sygsoft Holland (*Front / Middle / Rear* 3-position system [36]), and Augustine’s Virtual Organs [33].
3. **8-Channel (4 × Stereo):** Four simultaneous perspectives—**Close, Front, Middle, Rear**—as implemented in Piotr Grabowski’s 65-stop Nancy Cathedral Cavaillé-Coll sample set [26].

#### Wet/Surround vs. Dry vs. "Brut" (Extra-Dry) Sample Sets
Jiří Žůrek’s technical essays draw a sharp acoustic boundary between **wet/surround** sets and **dry** sets [3][4][5]:
- **Why surround/wet sets fail in churches:** Surround sets are engineered specifically for **acoustically dry home/studio rooms** with near-field monitoring (1–3 m, ideally ~1 m from speaker to ear) [3]. Playing a wet or surround sample set in a reverberant church causes catastrophic double reverberation. Crucially, **truncating release tails does not fix this**: room reflections and diffuse field energy are permanently baked into the entire attack and sustain waveform, so truncating tails merely clips the decay unnaturally while leaving the sustain muddy and veiled [3].
- **Why conventional close-miked dry sets disappoint:** Recording inside or immediately beside the organ case captures harsh, ugly near-field turbulence and unblended harmonics [5]. Žůrek candidly admits that across 25 years of dry church installations, close-miked **Principal 16'/8'**, **Octave 4'**, and especially **Trumpets** never sounded fully convincing regardless of voicing or speaker optimization [4].
- **The "Brut" (decomposition & re-synthesis) frontier:** In 2026, Žůrek reported finally achieving convincing dry Principals and Trumpets for church installation (Lomnice nad Popelkou) only by abandoning pure close-miking in favor of a new recording methodology combined with **extensive sound analysis, decomposition, and re-synthesis**—termed *"brut"* (beyond extra-dry) samples [4].

---

### 4. Tremulant Recording vs. Algorithmic Synthesis

A real organ tremulant periodically modulates wind pressure in a wind trunk or windchest (typically at 4–7 Hz), inducing coupled, pipe-dependent oscillations in **amplitude, fundamental pitch, harmonic spectrum, and speech stability**. Producers handle tremulants in three ways:

1. **Chromatically Sampled Tremulants:** Every pipe on tremulant-equipped divisions is recorded twice—once dry/normal and once with the physical tremulant engaged. Adopted across flagship instruments by **Sonus Paradisi** [1][15], **Voxus** (all stops recorded separately with tremolo [32]), **OrganArt Media** (*native tremulant sounds, no simulation* [27]), **Milan Digital Audio** (*OST™ – Original Sampled Tremulant* [34]), and selectively by **Piotr Grabowski** (e.g., Nancy Positif chromatically sampled, Récit artificial [26]).
   - *Advantage:* Captures exact pipe-specific harmonic and aerodynamic quirks.
   - *Disadvantages:* Doubles field recording time and **nearly doubles RAM consumption** for affected divisions [1][2]; tremulant rate and depth are permanently frozen; and switching the tremulant mid-note requires crossfading between two independent sample sets (which can cause phase cancellation or unnatural crossfade dips if the tremulant phase is not carefully aligned). GrandOrgue handles this via `Pipe999IsTremulant` (`0` = off, `1` = on) [23].
2. **Algorithmic / Modelled Tremulants:** Real-time LFO or wind-model modulation applied to normal pipe samples (used in Hauptwerk, GrandOrgue, and Sweelinq, and on RAM-constrained or older sets such as Grabowski’s Friesach [25]).
   - *Advantage:* Zero extra RAM, continuous on/off transitions without phase-mismatched crossfades, user-adjustable rate/depth.
   - *Disadvantage:* Naive uniform LFOs sound mechanical or "seasick" because every pipe modulates identically without authentic spectral/timbral coupling.
3. **Dual-Channel L/R Split Artificial Tremulants:** To bridge the realism gap without doubling RAM, Sonus Paradisi introduced **L/R split ranks**, splitting stereo pipe recordings into independent Left and Right mono ranks (loaded as mono in Hauptwerk to avoid RAM bloat) so Hauptwerk’s tremulant model can modulate the two stereo channels slightly differently [14].

---

### 5. Post-Production, Editing, and Mastering Workflows

Transforming raw multi-track night recordings into a playable virtual instrument typically consumes **months of meticulous studio work** per organ. While commercial studios use custom in-house DSP suites (such as **Prospectum’s 64-bit double-precision `VPOLab` / `MLP©-System`** [28][29], **OrganArt Media’s `OSM`**, and **Sonus Paradisi’s proprietary multi-step pipeline** [2]), Lars Palo has publicly documented the canonical open-source production chain—**Audacity (32-bit float internal)** → **Nick Appleton’s `NoiseReduce`** → **Audacity slicing/export** → **Nick Appleton’s `Autoloop`** → **Lars Palo’s `LoopAuditioneer`** → **`Praat` spectral pitch verification** → **`jMakeOdf` / ODF authoring** [18][19][20][22]—which illuminates the exact DSP trade-offs every producer faces.

#### Step 1: Octave Chunking and Spectral De-noising
Working internally at **32-bit float** (or 64-bit float in Prospectum’s VPOLab) at the native recording sample rate prevents cumulative quantization loss across editing passes [19][29]. Raw stop recordings are first split into **octave chunks** alongside a dedicated silence/noise clip and a single "test note" per octave [18].

Lars Palo cites a practical **−70 dB noise floor rule of thumb**: if background noise (blower hum, chest leaks, preamp hiss) exceeds −70 dB, spectral de-noising is mandatory to prevent intolerable additive hiss when dozens of pipes sound together [18]. Using spectral subtraction tools (e.g., Nick Appleton’s `gnp`/`nr`, iZotope RX, or custom multi-stage algorithms):
- **FFT Window Size Tradeoff:** Profiles are tested across FFT sizes of **4096, 8192, and 16384 samples** [18]. Higher sample rates, softer stops, and bass octaves demand larger FFT windows for frequency selectivity, **but large FFT windows smear time-domain transients and dull the crispness of pipe attack chiff** [18].
- **Transient Protection (`PEAK_DELAY`):** Backward look-ahead protection (typically −100 ms, never exceeding −150 ms) preserves initial chiff before the steady tone peaks [18].
- **Dynamic Attenuation & Octave High-Pass Filtering:** Thresholds suppress noise heavily during quiet tails (targeting −90 dB floor / −60 dB max reduction) while backing off during strong pipe tones; a per-octave high-pass filter set roughly a minor third below the octave’s lowest note (e.g., 55 Hz for an 8' lowest octave) strips subsonic rumble and low-frequency tracker thumps cleanly [18].

#### Step 2: Slicing, Trimming, and Directory Structuring
After de-noising, octave tracks are sliced into individual note files (e.g., `036-C.wav`, `036-C_2.wav` for alternate attacks, and subfolders `rel00150/`, `rel00500/` for duration-specific releases [19]). Producers zoom vertically on waveform amplitude to place attack start points at **dual-channel zero crossings** (avoiding clicks without clipping the earliest micro-milliseconds of air-jet chiff) and preserve decay tails down to complete silence rather than applying abrupt fade-outs [19]. Only at final export is audio converted to the delivery format (usually 24-bit / 48 kHz) with careful attention to dither settings [19].

#### Step 3: Multi-Loop Construction and Release Phase Alignment
Because organ notes sustain indefinitely, every pipe requires seamless sustain loops inside the steady-state region:
- **Multiple Randomized Loops:** A single short loop creates an obvious, hypnotic rhythmic pulsing—especially noticeable in complex harmonic spectra and reverberant spaces. Producers therefore embed **3 to 4 overlapping loops** (and up to **8 seamless loops per note** in Milan Digital Audio’s St. Eucaire [34]) that the playback engine traverses in randomized order [2].
- **Natural Matching vs. Crossfade Loops:** Tools like `Autoloop` and `LoopAuditioneer` search for natural waveform- and spectrum-matched zero-crossing boundaries [22]. When beating ranks (mixtures, celestes, unsteady historic pipes) resist natural matching, producers apply **loop crossfades** (either baked offline in `LoopAuditioneer` or executed live via GrandOrgue’s `Pipe999LoopCrossfadeLength`, 0–3000 ms [22][23]).
- **Release Cue Placement and Phase Alignment:** Release markers (`cue ` chunks) are snapped to low-RMS points or exact steady-state transitions [22]. Crucially, Žůrek emphasizes that **each separate release sample must be phase-aligned to the sustain loop** so that jumping from loop playback to the release tail on key-off produces neither an audible click nor a transient comb-filtering dip [2].

#### Step 4: Tuning Measurement, Non-Destructive Metadata, and Intentional Imperfection
Early VPO workflows destructively pitch-shifted WAV files in audio editors to force equal temperament [20]. Modern workflows strictly separate **raw audio preservation** from **pitch metadata**:
- **Pitch Detection & Tagging:** Batch pitch analyzers (`LoopAuditioneer` combining FFT, Harmonic Product Spectrum [HPS], and time-domain algorithms, backed up by manual spectral peak inspection in **Praat** for difficult low or harmonic-rich pipes) measure each pipe’s exact speaking frequency and write `dwMIDIUnityNote` and `dwMIDIPitchFraction` into the WAV `smpl` chunk without touching a single PCM sample [20][22].
- **Harmonic Number Mapping:** In the ODF, each rank (and individual breakback pipes in mixtures) receives a `HarmonicNumber` ($64 / \text{foot\_length}$: e.g., $8$ for 8', $16$ for 4', $24$ for $2\frac{2}{3}'$) so the engine can compute exact cents offsets for arbitrary historical temperaments (Werckmeister, Vallotti, Meantone, Kirnberger, Neidhardt) [20][23].
- **The Paradox of "Perfect" Tuning:** Žůrek documents that **a perfectly tuned virtual organ sounds sterile, thin, and electronic** [11][12]. Even hours after a master organ builder finishes tuning a real organ, individual pipes exhibit random deviations of **±3 to ±5 cents—and often up to ±15 cents** [12][13]. When users switch away from *Original Organ Tuning* to a mathematical temperament chart, those organic micro-deviations vanish. To counter this without breaking stereo phase coherence (since Hauptwerk’s naive random pitch error can detune Left and Right channels of the same pipe against each other!), Sonus Paradisi introduced controllable **Pipe Detuning** and **Pipe Coupling** sliders that simulate a dynamic chorus effect where slightly mistuned pipes pull closer together during the first second of speech [11][12].
- **Repitching Aliasing & Sample Rate Sensitivity:** Live retuning—triggered continuously by temperament changes, $A=440$ pitch shifts, wind models, tremulants, and detuning—exposes the quality of the playback resampler [8][10]. Žůrek’s 2 kHz and 3 kHz pure-sine tests revealed severe audible sub-harmonic aliasing in Hauptwerk 4.2 (and HW 6/7 "lower" quality) at shifts as small as **±10 cents**, ruining high-pitched aliquots and mixtures [8][9][10]. While doubling sample rate from 48 kHz to **96 kHz cuts repitching harmonic distortion and aliasing in half**, upgrading the interpolator itself (Hauptwerk 6/7 "medium" or "higher" audio quality) eliminated audible aliasing at **both 48 kHz and 96 kHz** [9][10].

---

### 6. File Formats, Metadata, Compression, and Footprint

#### RIFF WAV Metadata (`smpl` and `cue ` Chunks)
Across both Hauptwerk and GrandOrgue, uncompressed PCM `.wav` (or losslessly compressed `.wv` / `.wpk`) with standard RIFF metadata chunks forms the universal interchange foundation [22][23]:
- **`smpl` (Sampler) Chunk:** Stores `dwMIDIUnityNote` (nearest MIDI note number), `dwMIDIPitchFraction` (32-bit fractional semitone offset above the unity note, allowing sub-cent precision), and an array of sample loop descriptors (start sample frame, end sample frame, loop type, play count) [20][23].
- **`cue ` Chunk:** Stores sample-accurate marker offsets inside a waveform. When an attack and its default release reside in a single WAV file, the `cue ` marker marks the exact release onset; in standalone release files, if a `cue ` marker exists, GrandOrgue begins release playback from that marker [23].

#### Bit Depth and Sample Rate Trade-Offs
- **Standard Delivery:** **24-bit / 48 kHz** is the de facto commercial standard across Sonus Paradisi, Piotr Grabowski, OrganArt Media, Prospectum, Lavender Audio, Voxus, and Milan Digital Audio [15][25][27][28][30][32][34]. A few sets deliver 44.1 kHz (older GrandOrgue sets) or 96 kHz (niche audiophile editions).
- **Load-Time Bit-Depth Reduction:** Because Hauptwerk and GrandOrgue traditionally load the entire organ into physical RAM for zero-dropout high polyphony, users often down-convert bit depth at load time. However, Žůrek’s controlled spectral comparison (24-bit vs. 20-bit vs. 16-bit vs. 14-bit in Hauptwerk) demonstrated [7]:
  - **24-bit:** Pristine noise floor; reverb tails decay completely to silence.
  - **20-bit (compressed):** Virtually indistinguishable from 24-bit while significantly reducing RAM—Žůrek’s recommended optimum [7].
  - **16-bit:** Audible quantization hiss accumulates across polyphonic releases, and the quietest reverb tails break up prematurely as they hit the 16-bit noise floor ("emergency" mode only) [7].
  - **14-bit:** Unusable musically due to prominent quantization hiss and harmonic distortion [7].

#### Packaging, Compression, and DRM Landscape
- **GrandOrgue (Open):** Reads plain `.wav` files and **WavPack 4/5 (`.wv`/`.wpk`)** lossless compression (non-hybrid mode, preserving all RIFF `smpl`/`cue ` metadata; recommended encoding flag `-x6`), referenced by plain-text `.organ` INI-style ODFs [23]. Zero DRM; transparent directory inspection and community ODF sharing.
- **Hauptwerk (Commercial / Proprietary):** Packages WAVs, XML ODFs, graphics, and temperaments into `.CompPkg.Hauptwerk` archives. Since Hauptwerk 5 (2019), commercial sets are typically **encrypted and tied to PACE iLok** authorization (though some producers like Sonus Paradisi’s older releases shipped unencrypted plain WAVs [15]). In RAM, Hauptwerk’s real-time **lossless memory compression saves roughly 30–45%** (e.g., Lavender Audio’s Hereford 23-stop drops from 7,625 MB uncompressed to 4,605 MB compressed at 24-bit [30]).
- **Sweelinq (Closed Cloud/Subscription):** Uses a proprietary encrypted format distributed and cached directly through the Sweelinq client (requiring 12–16 GB RAM and 60–512 GB SSD storage, with periodic internet license checks) [35]. Fast load times and unified UX come at the cost of a closed, non-interoperable library.

#### Real-World Sample Set Footprints
Sample set sizes span more than two orders of magnitude—from early compact single-release stereo sets to modern 8-channel symphonic cathedrals:

| Sample Set | Producer | Stops / Divisions | Audio Spec & Channels | Footprint / RAM (Lossless Compressed) |
| :--- | :--- | :--- | :--- | :--- |
| **Stiehr-Mockers (Romanswiller, 1843)** | Jeux d'orgues (Joseph Basquin, 2000) | 16 stops, 2M+P | Early generation stereo WAV | **~174 MB** disk download (compact early-era baseline) [37] |
| **Frauenkirche Neckarsulm (Schäfer, 1895)** | Prospectum (V2) | 5 stops, 1M+P | 24-bit/48 kHz, **6-ch** (direct/indirect/church), 3 releases, no denoising | **3.1 GB** RAM (24-bit) [28] |
| **Hereford Cathedral (Willis, 1892) – 23-stop** | Lavender Audio | 23 stops (subset of 67), 3M+P | 24-bit/48 kHz, stereo wet, multi-loop/multi-release | **4.6 GB** (24-bit comp) / **7.6 GB** (24-bit uncomp) / **2.4 GB** (16-bit comp) [30] |
| **Steinkirchen (Schnitger, 1687)** | OrganArt Media | 28 stops, 2M+P | 24-bit/48 kHz, **4-ch** Surround/VAP, native trem, open+closed BW doors | **9.1 GB** (20-bit, 4-ch) / **6.0 GB** (16-bit, 4-ch) / **3.0 GB** (16-bit, 2-ch) [27] |
| **Friesach (Eisenbarth, 2000)** | Piotr Grabowski (Free) | 44 stops, 3M+P | 24-bit/48 kHz, **2-ch** Stereo, artificial tremulant | **13 GB** (24-bit) / **6.6 GB** (16-bit) [25] |
| **Rotterdam Laurenskerk (Marcussen, 1973)** | Sonus Paradisi | 85 stops, 4M+P | 24-bit/48 kHz, **4-ch** Surround (6 s reverb), 3 releases, sampled trems | **45 GB** (24-bit mono-split) / **38.5 GB** (20-bit) / **23.5 GB** (16-bit); ~60 GB uncomp [15] |
| **Nancy Cathedral (Cavaillé-Coll, 1861)** | Piotr Grabowski | 65 stops, 4M+P | 24-bit/48 kHz, **8-ch** (4×Stereo: Close/Front/Middle/Rear), Positif sampled trem | **83 GB** (24-bit, 8-ch) / **43 GB** (16-bit, 8-ch) / **23 GB** (24-bit, 2-ch) [26] |

---

### 7. Producer Ecosystem & Comparative Production Methodologies

| Producer / Project | Key Figures / Region | Primary Platforms | Signature Capture & Processing Philosophy |
| :--- | :--- | :--- | :--- |
| **Sonus Paradisi** | Jiří Žůrek (Czechia) | Hauptwerk (+ select GrandOrgue) | Largest historic European/US catalog. 24-bit/96 kHz night captures (6–11 s), 2→4→6-ch surround (Direct/Diffuse/Rear), 3+ releases, sampled tremulants + L/R split dual-channel model, proprietary multi-step denoising, Pipe Coupling/Detuning, pioneering "brut" re-synthesized dry sets [1][2][4][6][11]. |
| **Inspired Acoustics** | Budapest, Hungary | Hauptwerk, Kontakt | Large simultaneous arrays (up to 40 channels), First- and Higher-Order Ambisonics (HOA), "semi-dry" capture methodology, Advanced Pipe Organ Measurements (APM); major multi-channel sets (Mannheim 43+ GB, Urakami, Kolozsvár) [39]. |
| **OrganArt Media** | Prof. Helmut Maier (Germany, est. 2002) | Hauptwerk | **Original Sound Mapping (OSM)**, early pioneer of multi-release sampling, 4-ch Surround / Variable Audio Perspective (VAP), strictly native sampled tremulants, dual-state capture of physical enclosure doors (Steinkirchen Brustwerk open/closed) [27]. |
| **Prospectum** | Heilbronn, Germany | Hauptwerk (+ GrandOrgue crossgrades) | Donationware/restoration-focused model; reference Schoeps CMC6 + RME capture; **MLP©-System** and 64-bit double-precision **VPOLab©** DSP/voicing; zero-denoising blower-off bellows capture (Neckarsulm V2); semi-dry + true stereo IR sets (Anloo V2) [28][29]. |
| **Lavender Audio** | UK (DCSB Audio) | Hauptwerk | English Cathedral & Romantic specialists (Hereford Willis, Armley Schulze, Haverhill Binns, St Mary-le-Bow). Schoeps/DPA/AKG mics, ORTF and multi-perspective wet setups, 24-bit/48 kHz, multi-loop/multi-release [30][31]. |
| **Piotr Grabowski (`pgorgan`)** | Sound engineer, Warsaw, Poland | Hauptwerk (earlier sets also GrandOrgue) | Celebrated free catalog (including Friesach 44 stops) plus flagship commercial multi-channel sets up to **8 channels / 4 stereo pairs** (Nancy Cathedral 83 GB RAM). Stopped releasing new GrandOrgue editions due to perceived audio-engine divergence vs. Hauptwerk [24][25][26]. |
| **Voxus Virtual Organs** | Marien Stouten, Bert-Jan de Waard, Roland van den Berg (Netherlands, est. 2009) | Hauptwerk | Dutch historic organs; 24-bit/48 kHz, 4-ch surround, 3-level multirelease (extended, portato, staccato), **100% sampled tremolo on all stops** [32]. |
| **Augustine's Virtual Organs (AVO)** | Augustine Takats (Hungary) | Hauptwerk | Accessible/affordable and free Hungarian & European organs; 16/24-bit 48 kHz wet stereo and 4–6 ch surround sets, multi-loop/multi-release [33]. |
| **Milan Digital Audio (MDA)** | Brett Milan (USA, est. 2002; Hauptwerk owner since 2008) | Hauptwerk | Flagship Hauptwerk creator & developer; **Perspective Mixer** (independent organ + church mic positions), up to 8 loops & 4 releases per note, **OST™** sampled tremulants, extended virtual consoles (St. Eucaire, Salisbury, Bovenkerk) [34]. |
| **Sygsoft Holland & Sweelinq** | Fred de Jong / Rietje Raatgeep (Sygsoft); Orgelmakerij Noorlander (Sweelinq, NL) | Hauptwerk (Sygsoft); Proprietary app (Sweelinq) | Sygsoft pioneered 3-position / 6-channel (Front/Middle/Rear) Dutch sets using Neumann mics [36]. Sweelinq delivers a subscription-based, fast-loading closed ecosystem across Windows/macOS/Linux with strong wind modeling and multi-channel surround playback [35]. |
| **Contrebombarde / Open Community** | Lars Palo (Sweden), Joseph Basquin (*Jeux d'orgues*), Graham Goode, Nick Appleton | GrandOrgue, Hauptwerk | Contrebombarde Concert Hall serves as the primary global showcase and forum [38]. Lars Palo (Bureå, Piteå MHS, Kalvträsk, Norrfjärden) authored both the definitive open sampling guide and `LoopAuditioneer`; Nick Appleton contributed `NoiseReduce` and `Autoloop`; Basquin's 2000 Stiehr-Mockers launched the open sample-set movement [16][22][37]. |

---

### 8. Fundamental Limitations of Sampling Pipe Organs

Even with 8-channel 24-bit/96 kHz captures and 80+ GB of RAM, pure sample playback hits hard physical and acoustical walls because a pipe organ is a **coupled, nonlinear, time-varying physical system**, whereas a sample set is a **linear superposition of isolated static snapshots**:

1. **Frozen Temperament and Un-retunable Compound Stops:** Single-rank pipes can be retuned via high-quality resampling, but **resampling shifts formants and transient timing** alongside pitch (a +50 cent shift speeds up attack chiff and shifts pipe-body resonances upward). Far worse, **multi-rank stops (Mixtures, Cymbels, Sesquialteras, Cornets, Voix Célestes)** are recorded as a single blended audio file per key: the internal harmonic intervals (pure fifths, thirds, octaves) between the 3 to 8 simultaneous pipes are permanently fused together. Switching a sample set from Equal Temperament to Quarter-Comma Meantone retunes the *entire mixture chord* rigidly without adjusting its internal fifths or thirds, causing clashing beats against the retuned foundation ranks.
2. **Static Wind Snapshot vs. Dynamic Aerodynamic Coupling:** Every pipe is recorded in isolation under a single nominal wind pressure. In a real organ—especially historic flexible-wind instruments with wedge bellows—large chords drop chest pressure ("wind robbing"), altering not just pitch and amplitude, but **mouth-jet velocity, transient attack duration, harmonic tilt (overtone brightness), and edge-tone noise**. Software wind models can only modulate playback speed (pitch), gain, and a generic low-pass filter on the static recording; they cannot reproduce genuine pressure-dependent bifurcation of pipe speech or chiff evolution.
3. **Zero Acoustic Pipe-to-Pipe Coupling:** When two adjacent pipes on a windchest speak simultaneously at nearly the same pitch (or harmonic ratio), their acoustic radiation fields physically interact through the air—producing **frequency pulling / phase locking (pipe coupling)** and acoustic intermodulation/difference tones. Digital summing of isolated WAV recordings simply adds waveforms linearly with zero physical interaction. Even Sonus Paradisi’s clever *Pipe Coupling* slider is a heuristic pitch-envelope approximation rather than true acoustic coupling [11].
4. **The Swell Box Fallacy:** Real swell boxes do not behave like uniform gain attenuators or simple first-order low-pass filters. Lars Palo’s empirical spectral measurements across three real organs (his home pipe organ, Bureå Church, and Bureå Funeral Chapel) proved that closing swell shutters produces **complex, organ-specific, non-monotonic transfer functions**—e.g., reaching 10–15 dB attenuation around 400 Hz, dipping *back down* to ~10 dB between 2.5–6 kHz due to louver diffraction and box resonance modes, then climbing toward 15–20 dB above 8 kHz (or falling off above 12.5 kHz in another box) [21]. Moreover, closing shutters alters the **3D radiation pattern and direct-to-reverberant ratio** inside the church—something a single filter on a wet sample cannot recreate unless shutters are recorded at multiple positions (exponentially increasing RAM).
5. **Baked-In Room Acoustics vs. Static Convolution Limits:** Wet/surround sample sets lock the player into one room and fail completely in reverberant spaces [3]. Conversely, close-miked dry sets paired with standard stereo convolution reverb fail to match surround sets because: (a) close miking captures an unnaturally harsh near-field spectrum (especially on Principals and Reeds) [4][5]; and (b) a single stereo impulse response treats every pipe in a 10-meter-wide organ case as radiating omnidirectionally from the exact same point in space, erasing the pipe-specific early reflections and directional radiation patterns of facade vs. interior vs. horizontal chamade ranks.
6. **Repetition Staticity and Finite Release Quantization:** Even with 4 releases and 8 randomized loops, pressing the same key repeatedly triggers the exact same attack transient (unless multi-attack layers are recorded, multiplying RAM), and releasing a note right across a millisecond threshold (e.g., 149 ms vs. 151 ms) steps discretely between two distinct release recordings rather than evolving continuously with the room’s real-time energy state.
7. **Non-Separable Noise and Thermal Snapshots:** Despite spectral de-noising, subtle trade-offs persist between residual additive floor and transient smearing [18], and every pipe remains frozen at the exact temperature, humidity, dust buildup, and regulation state of the night it was recorded.

---

## Implications for Schwellwerk

To achieve a **10× improvement in sound quality, performance, and usability** over Hauptwerk and GrandOrgue, Schwellwerk must solve both sides of the ecosystem equation: **(A) playing existing open sample sets better and faster than GrandOrgue/Hauptwerk**, and **(B) defining a clean, open, next-generation sample format and hybrid capture specification** that removes the historical bottlenecks of WAV-in-RAM sampling.

### 1. Backward Compatibility with Better DSP & Resource Architecture
- **Native Ingestion of Legacy Open Sets:** Support GrandOrgue `.organ` ODFs, standard RIFF WAV (`smpl` + `cue `), and WavPack lossless archives natively, so Schwellwerk launches with an immediate library of free/open sets (Lars Palo, Friesach, Bureå, Jeux d’Orgues, Prospectum/Sonus Paradisi GrandOrgue editions).
- **Zero-Aliasing Resampling Everywhere:** Follow Žůrek’s 2 kHz/3 kHz findings [8][9][10]: make high-order band-limited / polyphase sinc interpolation the non-negotiable default at 48 kHz and 96 kHz so temperament switching, wind sag, and detuning never inject sub-harmonic aliasing into high aliquots and mixtures.
- **Hybrid Streaming + RAM Pre-Buffer (Breaking the 64–128 GB RAM Wall):** Hauptwerk’s all-in-RAM design forces users to buy 64–128 GB RAM workstations or degrade 24-bit sets to 16-bit (causing audible release-tail breakup [7]) just to load an 8-channel cathedral like Grabowski’s Nancy (83 GB [26]). Modern NVMe SSDs deliver 3–7 GB/s random read throughput with <100 µs latency. Schwellwerk should keep **only the attack pre-buffer (e.g., first 50–150 ms of every pipe + loop tables)** resident in RAM at full 24-bit/32-bit fidelity, while **asynchronously streaming sustain loops and multi-second release tails directly from NVMe** using compressed seekable audio blocks. A 60 GB 6-channel cathedral could load in **<2 seconds** and run in **<4–8 GB of RAM** with zero 16-bit degradation!

### 2. Proposed Next-Generation Format: Schwellwerk Open Organ Package (`.sworg`)
Rather than brittle `.ini` files referencing tens of thousands of loose `.wav` files with fragile binary RIFF chunks, Schwellwerk should define an open, versioned, single-file (or modular multi-pack) archive format—**`.sworg`**—engineered for both streaming performance and hybrid physical/spectral synthesis:

1. **Container & Codec Layer:**
   - Seekable, block-indexed archive (e.g., ZIP-uncompressed-container or custom memory-mappable chunk index) holding **seekable lossless frames** (e.g., WavPack/FLAC/custom rice-coded 24-bit frames with 4–8 ms seek blocks) so attack headers load instantaneously into RAM and tails stream zero-copy from NVMe.
   - **Time-aligned multi-channel interleaving by perspective:** Store synchronized perspectives (e.g., Direct, Diffuse, Rear, or HOA B-format) in separate streamable perspective packs so users can download or mount only the perspectives they need, while guaranteeing sample-accurate phase lock across all channels.
2. **Structured Declarative Manifest (TOML/JSON + Binary Index):**
   - Replaces legacy ODF boilerplate with typed schemas for windchests, divisions, pipe plantations (exact 3D $(x,y,z)$ coordinates and radiation orientation per pipe), harmonic ratios, stop compositions, mechanical actions, and UI layouts.
   - Explicit **non-destructive pitch & tuning tables** (floating-point Hz + cents + recording temperature + original temperament curve) decoupled from audio data.
   - **Per-pipe spectral/envelope sidecar metadata** (precomputed during packaging): attack transient duration, steady-state harmonic spectrum, noise-floor profile, RMS envelope, and exact phase-zero loop/release splice maps—enabling instant phase-locked release crossfades without runtime heuristics.
3. **First-Class Support for Measured Acoustic Models:**
   - **Measured Swell-Box Transfer Profiles:** Instead of a single cutoff knob, `.sworg` stores empirical multi-band magnitude/phase transfer curves (and optional direct-vs-diffuse ratio shifts) measured at 3–5 physical shutter angles (0%, 25%, 50%, 75%, 100% open), directly solving the non-monotonic real-world swell behavior Lars Palo measured [21].
   - **Decomposed Compound Stops (Un-fused Mixtures):** Encourage recording—or spectrally decomposing—individual chorus ranks inside Mixtures, Cornets, and Celestes where feasible (or storing per-rank harmonic metadata), allowing **true temperament-accurate retuning of mixtures** and independent physical voicing of every chorus rank.
   - **Multi-Pressure Calibration Probes (Hybrid Sample + Physics):** Rather than sampling every pipe at multiple wind pressures (impractical in the field), a Schwellwerk recording spec can capture **5–8 representative pipes per stop family** across 2–3 wind pressures (e.g., nominal, −10%, −20% via regulated wind or partial key depression) to extract parametric pitch-vs-pressure, amplitude-vs-pressure, and spectral-tilt-vs-pressure curves. Schwellwerk’s real-time wind engine then drives authentic, pipe-family-specific timbral and pitch modulation on standard single-pressure pipe samples.
   - **Dry + Spatial Field Separation ("Brut" + Directional IRs / HOA):** Support storing ultra-clean direct/de-reverberated ("brut") pipe recordings alongside **per-division or per-windchest directional / Higher-Order Ambisonic (HOA) impulse responses** (rather than one global stereo IR). This solves both the church-installation double-reverb failure [3] and the artificiality of single-point convolution reverb, letting users place any organ into any virtual space—or a live church—with true spatial separation across pedal towers, Rückpositiv, Hauptwerk, and Swell.

### 3. Open Automated Capture & Production Toolchain (`schwellwerk-studio`)
Sample set production today is bottlenecked by weeks of tedious manual Audacity slicing, `nr.conf` tweaking, and `LoopAuditioneer` clicking [18][19]. If Schwellwerk ships an **open-source capture and mastering CLI/GUI suite** alongside the player, it becomes a magnet for independent producers (like Lars Palo, Piotr Grabowski, Prospectum, and regional organ societies):
- **Guided Field Capture Mode:** Supports MIDI-driven automated chromatic recording (with configurable staccato/portato/long durations and automatic room-decay floor monitoring so the next note triggers as soon as the tail hits noise floor), logs room temperature/humidity continuously via USB sensor, and enforces a noise-profile capture before every stop.
- **Automated Mastering Pipeline:** Automated transient-aware spectral de-noising (preserving chiff via time-frequency separation), zero-crossing slicing, multi-loop search with spectral-continuity scoring, phase-locked release alignment, automatic Praat-grade fundamental pitch estimation (with outlier flagging for human review), and one-click `.sworg` compilation and validation.
- **Continuous Release-Energy Synthesis Option:** For sets recorded with only 1–2 release lengths (or dry + directional IR), provide an optional physics-informed release synthesizer that dynamically scales early vs. diffuse release energy continuously by exact note hold duration, eliminating discrete staccato/portato step artifacts.

---

## Open questions

1. **Direct-to-Diffuse Separation ("Brut" Extraction) from Existing Wet Recordings:** Jiří Žůrek’s 2026 report notes that convincing dry Principals and Trumpets required *"extensive sound analysis, decomposition, and subsequent re-synthesis"* [4]. Can modern dereverberation and harmonic-plus-residual decomposition (e.g., WPE dereverberation + sinusoidal/transient/noise modeling) extract artifact-free "brut" pipe sources from close-miked church recordings without destroying pipe chiff and authentic brassy reed transients?
2. **NVMe Streaming Polyphony Ceiling:** Under worst-case symphonic tutti (e.g., 10-note chord + pedal × 40 stops × 4 stereo perspectives = 1,600–3,000+ simultaneous stereo streams), what attack pre-buffer duration (50 ms vs. 150 ms vs. 250 ms) and I/O scheduler design (`io_uring` / mmap / dedicated async reader ring buffers) guarantees zero audio dropouts on consumer PCIe Gen4 NVMe drives?
3. **Phase-Coherent Live Tremulant Switching & Synthesis:** When a producer provides a sampled tremulant alongside normal samples, what DSP phase-tracking or synchronous crossfade technique prevents comb-filtering glitches during mid-note tremulant engagement—and can a wind-coupled **spectral + pitch + amplitude physical tremulant model** calibrated from 1–2 reference tremmed pipes per rank rival full chromatically sampled tremulants at 1/20th the storage cost?
4. **Pipe-to-Pipe Acoustic Coupling Without Physical Modeling Every Pipe:** Can Schwellwerk approximate genuine inter-pipe acoustic phase pulling and acoustic beating between neighboring pipes on the same windchest (using each pipe’s 3D coordinates and live fundamental frequencies) cleanly in the hybrid sampler engine without introducing unnatural detuning artifacts?
5. **Commercial Ecosystem & Creator Economics:** High-end commercial producers (Sonus Paradisi, Inspired Acoustics, OrganArt Media, Milan Digital Audio, Piotr Grabowski) invest weeks of travel, church fees, and months of studio editing—and rely on Hauptwerk/iLok DRM to protect €100–€600 libraries. What licensing, open-vs-protected packaging, or revenue-sharing strategy would persuade top-tier producers to publish native `.sworg` editions alongside Hauptwerk?

---

## Sources

1. Sonus Paradisi (Jiří Žůrek). *Sampling Process*. https://www.sonusparadisi.cz/en/features-51/samplingprocess.html
2. Sonus Paradisi (Jiří Žůrek). *From Samples To Model*. https://www.sonusparadisi.cz/en/features-51/from-samples-to-model.html
3. Sonus Paradisi (Jiří Žůrek). *How to Get the Best Sound from a Surround Sample Set (And Where They Fail)*. https://www.sonusparadisi.cz/en/blog/how-to-get-the-best-sound-from-a-surround-sample-set-and-where-they-fail/
4. Sonus Paradisi (Jiří Žůrek). *Dry sample sets – revisited!* https://www.sonusparadisi.cz/en/blog/dry-sample-sets-revisited/
5. Sonus Paradisi (Jiří Žůrek). *Warning on dry sample sets*. https://www.sonusparadisi.cz/en/blog/warning-on-dry-sample-sets/
6. Sonus Paradisi (Jiří Žůrek). *How to use 6-channel surround sample sets*. https://www.sonusparadisi.cz/en/blog/how-to-use-6-channel-surround-sample-sets/
7. Sonus Paradisi (Jiří Žůrek). *Try loading in 20-bit! (Do not load in 16-bit)*. https://www.sonusparadisi.cz/en/blog/do-not-load-in-16-bit/
8. Sonus Paradisi (Jiří Žůrek). *Aliasing due to repitching*. https://www.sonusparadisi.cz/en/blog/aliasing-due-to-repitching/
9. Sonus Paradisi (Jiří Žůrek). *Comparing 96kHz vs. 48kHz performance in HW 7*. https://www.sonusparadisi.cz/en/blog/comparing-96khz-vs-48khz-performance-in-hw-7/
10. Sonus Paradisi (Jiří Žůrek). *Audio improvements in Hauptwerk 6 and Hauptwerk 7*. https://www.sonusparadisi.cz/en/blog/audio-improvements-in-hauptwerk-6-and-hauptwerk-7/
11. Sonus Paradisi (Jiří Žůrek). *Pipe Coupling Phenomenon*. https://www.sonusparadisi.cz/en/blog/pipe-coupling-phenomenon/
12. Sonus Paradisi (Jiří Žůrek). *Pipe Organ Sounds Best When Out Of Tune*. https://www.sonusparadisi.cz/en/blog/pipe-organ-sounds-best-when-out-of-tune/
13. Sonus Paradisi (Jiří Žůrek). *How to Make a Hauptwerk Sample Set Sound Perfectly in Tune*. https://www.sonusparadisi.cz/en/blog/how-to-make-a-hauptwerk-sample-set-sound-perfectly-in-tune/
14. Sonus Paradisi (Jiří Žůrek). *Loading sample sets with L/R split ranks*. https://www.sonusparadisi.cz/en/blog/loading-sample-sets-with-lr-split-ranks/
15. Sonus Paradisi. *Rotterdam – Laurenskerk – Main Organ (Sample Set Specification)*. https://www.sonusparadisi.cz/en/organs/netherlands/rotterdam-laurenskerk-main-organ.html
16. Lars Palo. *Recording the samples*. https://familjenpalo.se/vpo/recording-samples/
17. Lars Palo. *Recording equipment*. https://familjenpalo.se/vpo/recording-equipment/
18. Lars Palo. *Noise reduction*. https://familjenpalo.se/vpo/noisereduction/
19. Lars Palo. *Resampling, change bitdepth & cutting to notes*. https://familjenpalo.se/vpo/individualnotecutting/
20. Lars Palo. *Tuning (Creating samplesets for GrandOrgue)*. https://familjenpalo.se/vpo/tuning/
21. Lars Palo. *Swellbox modeling*. https://familjenpalo.se/vpo/swellbox-modeling/
22. Lars Palo. *LoopAuditioneer – README & Feature Documentation*. https://github.com/larspalo/LoopAuditioneer
23. GrandOrgue Project. *GrandOrgue Help & ODF Specification (`help/grandorgue.xml`)*. https://github.com/GrandOrgue/grandorgue/blob/master/help/grandorgue.xml
24. Piotr Grabowski. *Virtual Pipe Organ Sample Sets – Info & FAQ*. https://piotrgrabowski.pl/info/
25. Piotr Grabowski. *Friesach (Pfarrkirche St. Bartholomäus, Eisenbarth 2000) – Sample Set Specifications*. https://piotrgrabowski.pl/friesach/
26. Piotr Grabowski. *Nancy (Cathédrale Notre-Dame-de-l'Annonciation, Cavaillé-Coll 1861) – Sample Set Specifications*. https://piotrgrabowski.pl/nancy/
27. OrganArt Media. *1687 Arp Schnitger Organ, Steinkirchen – Technical Details*. https://www.organartmedia.com/en/1687-arp-schnitger-organ
28. PROSPECTUM. *The Carl Schäfer Organ of Frauenkirche Neckarsulm (D) – Version 2*. https://www.prospectum.com/index.php?lang=en&id1=2&id2=202301
29. PROSPECTUM. *Radeker & Garrels Organ, Magnuskerk Anloo – Version 2 (VPOLab)*. https://www.prospectum.com/index.php?lang=en&id1=2&id2=12
30. Lavender Audio. *Hereford Cathedral Sample Sets – Technical & Memory Specifications*. https://www.lavenderaudio.co.uk/organs/hereford/page9.html
31. Lavender Audio. *The Organs (Catalog & Recording Philosophy)*. https://www.lavenderaudio.co.uk/organs/index.html
32. Voxus Virtual Organs. *About Us & Sample Set Characteristics*. https://voxusorgans.com/en/about-us
33. Augustine's Virtual Organs (Augustine Takats). *Loading a Hauptwerk surround sound sample in stereo mode*. https://hauptwerk-augustine.info/Stereo-from-surround.php
34. Milan Digital Audio. *1902 St. Eucaire Metz Cavaillé-Coll – Technical Specifications*. https://milandigitalaudio.com/1902-st-eucaire-metz-cavaille-coll/
35. Sweelinq (Orgelmakerij Noorlander). *About & System Requirements*. https://www.sweelinq.com/about/ and https://www.sweelinq.com/requirements/
36. Sygsoft Holland. *Hauptwerk Samplesets*. https://www.hauptwerk.nl/
37. Jeux d'orgues (Joseph Basquin). *Jeux d'orgues Virtual Organ Project*. https://jeuxdorgues.com/
38. Contrebombarde. *Contrebombarde Concert Hall*. https://www.contrebombarde.com/concerthall/home/front
39. Inspired Acoustics. *Virtual Pipe Organs & Spatial Audio Solutions*. https://inspiredacoustics.com/en/
