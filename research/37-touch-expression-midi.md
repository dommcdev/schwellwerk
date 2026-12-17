# Expression and Articulation via Keys and MIDI: Physics, Sensing, and Engine Architecture for Schwellwerk

## Summary

Expression on the pipe organ sits at an unusual intersection of aeroacoustics, biomechanics, and real-time control engineering. Unlike the piano, where hammer strike velocity directly governs dynamic loudness, an organ pipe speaks under constant chest wind pressure once its pallet opens. Yet generations of organists report that mechanical ("tracker") actions allow intimate control over pipe speech (*Anspracheverhalten*) and phrasing—a claim rigorously tested by Nolle & Finch [1], Pykett [2], Woolley [3][4], and Angster, Miklós & Rucz [5][6].

Five core conclusions guide Schwellwerk’s architecture:

1. **Pressure rise time (PRT) governs flue speech aeroacoustically.** Varying pipe-foot PRT over ~2–20 ms (1–10 fundamental periods) alters high-frequency precursors, upper-mode ("chiff") bursts, and oscillatory groove pressure peaks [1][2][5][6], while slow pallet closure prolongs termination pitch droop (up to ~1 semitone on `<1'` flue pipes) [2].
2. **Mechanical pluck constrains—but does not eliminate—finger modulation.** Woolley’s optical/pressure measurements across real tracker organs show that action compliance plus pallet **pluck** absorbs 10–40% of key travel before the pallet cracks, after which the pallet snaps open in **~20–45 ms** (typical ~30 ms)—well inside human reaction time (~100 ms) [3][4]. On release, airflow suction snaps the pallet shut ahead of the returning key (1.6 mm / **17.8%** of 9 mm dip on the Edinburgh model organ in Woolley 2006 p. 140; ~3 ms ahead at Radley College p. 183; the "~23%" figure cited in Woolley's post-2006 ISMA 2010 / *Diapason* 2013 summaries does not appear in the 2006 thesis — see [woolley-2006-actions.md](source-recovery/digital/woolley-2006-actions.md)) [3]. Consequently, most perceived "touch sensitivity" stems from **micro-timing, note duration, legato overlap, transient truncation on slow-speaking pipes, mechanical action noise, and shared wind-system pressure waves** [3][4], while direct pallet throttling remains real during slow feathering or half-depression [2][3].
3. **Existing VPOs leave clear architectural gaps.** Hauptwerk models multi-attack velocity switching, dynamic attack DSP, multi-stage releases, and shutter inertia [7]; GrandOrgue supports velocity-mapped attacks, rapid re-strike selection (`Pipe999MaxTimeSinceLastRelease`), and hold-time releases (`Pipe999MaxKeyPressTime`), but restricts swell enclosures to 7-bit CC / MSB-only RPN/NRPN with linear shelf attenuation and no shutter inertia [8]. Organteq 2 eliminates static repetition via aeroacoustic modeling [9], while Viscount and Rodgers largely confine velocity curves to orchestral voices or coarse attack delays [10][11].
4. **MIDI 2.0 (UMP) and continuous key-position sensors enable a virtual pallet model.** Legacy DIN MIDI introduces ~1 ms/message chord smear [12] and 7-bit swell zippering where real shutter acoustics are steepest ($k \in [0, 0.1]$) [13]. Native **MIDI 2.0 UMP** (16-bit velocity, 32-bit Per-Note Controllers, Jitter Reduction timestamps) [14][15] paired with contactless Hall-effect, optical, or inductive sensors (Pipe Organ Logic [16], UHT [17], QRS PNOscan [18], Azoteq [19], Osmose [20]) lets Schwellwerk drive a lumped-parameter pallet/groove ODE directly from key trajectory $x(t)$.
5. **Jitter—not mean delay—dominates latency perception.** Real organs exhibit 5–20 ms tracker transit, 50–100 ms electro-pneumatic lag, and 5–300+ ms pipe speech times, yet psychoacoustic studies (Wessel & Wright [21]; Jack et al. [22]) prove **$\pm 3\text{ ms}$ jitter** degrades perceived instrument quality. Schwellwerk must hold deterministic engine overhead under **8–10 ms latency** and **<0.5–1.0 ms jitter**.

---

## Detailed Findings

### 1. The Physics and Empirics of Pipe Organ Touch (Real Organs)

#### 1.1 Mechanical Action Dynamics and the "Pluck"
In a traditional bar-and-slider windchest, pressurized air fills the pallet box beneath a hinged wooden valve (the pallet), while the note channel (*groove*) above remains at atmospheric pressure until the key is pressed [3][5]. The pallet is held shut by two forces: the return spring (*compass spring*) and the static pressure differential acting across the closed pallet surface area [3]. Overcoming this pressure differential produces **pluck** (also called "top resistance")—a sharp initial tactile barrier typically adding 50–80 g on top of baseline spring force (yielding ~100–160 g total initial force on standard consoles, or ~50 g key force + 50 g pluck on a very light suspended action such as the 1978 Ahrend at Reid Concert Hall, Edinburgh) [3][23].

As the organist depresses the key, mechanical components inevitably flex: key levers and backfalls bend, rollers twist, trackers stretch, and felt/cloth bushings compress [3]. Once stored elastic energy exceeds the pluck force, the pallet cracks open; pressure equalizes almost instantly across the pallet, the resisting force collapses (often likened to "pushing a finger through a thin layer of ice"), and the pallet accelerates rapidly to "catch up" with the flexed linkage [3].

#### 1.2 Aeroacoustics of Pipe Speech (*Anspracheverhalten*) and Pressure Rise Time
From a fluid-dynamics standpoint, how a flue (labial) pipe speaks is extraordinarily sensitive to the **pressure rise time (PRT)** in the pipe foot [1][5][6]:

* **Jet formation, precursors, and next-mode bursts (Nolle & Finch, 1992):** Using an adjustable-PRT wind supply on stopped and open flue pipes, A. W. Nolle and T. L. Finch demonstrated that PRTs spanning roughly **1 to 10 fundamental periods** (on the order of ~2–20 ms for mid-range pipes) generate pronounced starting features: an initial high-frequency *precursor* (edge-tone/broadband vortex shedding at several times the fundamental frequency) followed by a transient burst dominated by the **next acoustic mode above the fundamental** (typically the octave in open pipes or twelfth in stopped pipes, colloquially heard as *chiff*) before the fundamental locks in [1]. Under very slow PRTs, phase conditions starve upper-mode self-oscillation, flattening or eliminating chiff and producing a soft, delayed speech; under extremely abrupt PRTs, the transient balance shifts again toward plosive impulse noise [1].
* **Lumped-parameter windchest coupling (Angster, Miklós & Rucz, 2017–2026):** Building on aeroacoustic jet-labium modeling (Fletcher, Verge, Hirschberg, Fabre) and acoustic studies at the Fraunhofer IBP and Budapest University of Technology and Economics, Judit Angster, András Miklós, and Péter Rucz analyzed flue pipe onset dynamics across the entire wind supply chain [5]. Recent work in *Acta Acustica* (2026) formulates a coupled **"three cavity – three channel" lumped-parameter model** from bellows to pallet box, groove, and pipe foot, showing how transient pressure evolution across milliseconds governs jet deflection, vortex shedding at the labium, and harmonic growth rates [6]. Related work by Malte Kob and colleagues further characterizes pipe wall vibrations and radiation coupling during transient onset [5].
* **Double pressure peaks and termination pitch droop (Pykett, 1996/2009):** Colin Pykett measured groove and pipe-foot transients on slider chests, noting that because air is compressible and pressure waves propagate at $\le 343\text{ m/s}$ (~30 cm/ms, slower in confined trunks), rapid pallet opening creates an initial air-expansion surge followed by a brief pressure dip before chest wind is replenished—producing a **double (or multi-peak) pressure oscillation** lasting at least **10 ms** (and often tens of milliseconds) [2]. Slower pallet opening smooths out these oscillatory peaks, changing the percussive character of the attack [2]. On key release, trapped compressed air in the groove bleeds out through the speaking pipes over tens of milliseconds; Pykett measured **termination pitch droop approaching a full semitone** on small flue pipes (`<1'` speaking length) as foot pressure falls toward zero [2]. While brief on a crisp release, holding a key partially depressed or releasing slowly prolongs this pressure starvation and pitch/timbre shift [2].

#### 1.3 The Empirical Counterpoint: Can Organists Actually Modulate Pallet Speed?
While aeroacoustics prove that *if* you vary PRT you change pipe speech, **Dr. Alan G. Woolley** (University of Edinburgh, collaborating with GOArt in Gothenburg and the Eastman School of Music) directly measured whether organists *actually* achieve continuous transient control during musical performance [3][4][23]. Using LED/photodiode and laser position sensors on keys and pallets, 1,000 fps high-speed cameras, force transducers, and groove pressure taps across multiple real tracker organs (including the Edinburgh model organ, the 1978 Ahrend at Reid Concert Hall, the 1998 Frobenius at Canongate Kirk, the Craighead-Saunders organ at Eastman/GOArt, and a ca. 1770 Italian organ in Rochester, NY), Woolley established several crucial quantitative facts [3][4][23]:

| Mechanical / Acoustic Phase | Measured Quantitative Finding (Woolley 2006–2013) | Implication for Finger Control |
| :--- | :--- | :--- |
| **Pre-pluck action flex** | Key moves **~40%** of total stroke before pallet opens on model organ (~0.8 mm / **~10%** even on light 50g+50g Ahrend suspended action) [3]. | Initial finger velocity is largely absorbed into elastic deformation of the linkage before wind flows. |
| **Pallet opening transit** | Pallet travels from crack to fully open in **~30 ms**; groove pressure peaks at **~45% pallet travel** (~57% key travel) [3]. | Best human reaction time is **~100 ms**; player cannot sense pluck release and brake finger force mid-stroke [3]. |
| **Key velocity perception vs. reality** | Organist (Dr. John Kitchen) believed he depressed key "5× faster"; measured key-to-bed time was ~2× faster, with all difference *before* pluck [3]. | When playing "fast" and "slow" octave notes simultaneously, player aligned *start of key motion*, creating a **~30 ms onset delay** and **~10 ms longer duration** on the "slow" note [3]. |
| **Key release & pallet seating** | Friction delays initial pallet closure; then airflow suction snaps pallet shut *ahead* of key, seating firmly with **~23% key return travel remaining** [3]. | Editing steady-state duration to match fast vs. slow releases yielded **no audible transient difference** in informal listening tests; slow release simply produced a **longer note** [3]. |
| **Slow-speaking pipe truncation** | On ca. 1770 Italian organ, pipe initially overblows to the **octave** before dropping to fundamental [3]. | A short note ("fast" attack) is heard mostly in the octave transient, whereas a longer note settles to the fundamental—creating a strong illusion of velocity-controlled timbre [3]. |
| **Wind-system pressure coupling** | Single note opening dropped pallet-box pressure and oscillated; release caused pressure spike (**up to ~35%** of steady pressure in Edinburgh model; also measured by Arvidsson & Bergsten at GOArt, 2009) [3]. | Prior note release pressure wave measurably alters the attack transient of the *following* note—and even fluctuates pluck force dynamically [3]. |

#### 1.4 Reconciling the Two Perspectives: How Organists Achieve Expression
Woolley’s and Pykett’s/Rucz’s findings do not contradict each other—they cleanly partition **what is physically real**:

1. **Rhythmic articulation, micro-timing, and legato overlap are the primary expressive channel.** Studying Joel Speerstra’s Baroque rhetorical figures (e.g., *transitus* paired fingering), Woolley showed wide, systematic variations in note onset timing, relative duration, release gaps, and legato overlap [3]. Because the pipe organ has no damper/sustain pedal, legato is achieved by controlled finger overlap (finger substitution, thumb glissando), allowing the steady-state tail of Note $A$ to overlap and psychoacoustically mask the chiff/onset transient of Note $B$. Conversely, rapid **repeated notes** in reverberant acoustics require intentional articulatory silence gaps so the release transient separates cleanly from the next attack transient; mechanically, re-striking faster than pallet closure and groove evacuation causes the pipe to stutter or re-speak with altered residual pressure [3][2].
2. **Action noise and tactile feedback are integral to player control.** Even when pallet speed falls into tight clusters (e.g., finger starting *on* the key vs. striking from *above* the key), the mechanical thump/click of keys hitting felt or trackers tensioning changes markedly with strike energy [3]. Equally important, pluck provides a crisp **tactile threshold**: the organist can rest fingers safely on keys without accidentally sounding notes, feeling exact mechanical engagement [3].
3. **Deliberate pallet throttling is real at the extremes.** On light, rigid suspended actions (short tracker runs, minimal elasticity) or during slow, deliberate key depression/partial depression (*half-touch* / slow release feathering), organists *can* modulate groove PRT enough to soften chiff, delay speech, or elicit flattened, breathy underblown timbres—a technique actively used in contemporary avant-garde organ repertoire (e.g., Ligeti’s *Volumina*, Cage, Kagel) as well as sensitive historical playing on chamber/choir organs [2][3].
4. **Historical electronic contrast: Hugh Le Caine’s *Touch Sensitive Organ* (1952–1957).** Precisely because traditional organ manuals act primarily as wind switches, Canadian pioneer Hugh Le Caine built a polyphonic electronic organ at the National Research Council of Canada with five spring-mounted proximity electrodes under every key [24]. By varying finger pressure and key depth, the player continuously controlled each individual note’s volume and attack curve (from gradual to percussive), demonstrating a century-old desire for per-note continuous keyboard expression beyond traditional organ switches [24].

---

### 2. Existing VPO and Digital Organ Approaches

#### 2.1 Hauptwerk and Sonus Paradisi
**Hauptwerk** (Milan Digital Audio) established the current reference standard for sampled VPO expression [7]:
* **Velocity-Sensitive Attack Modeling:** For sample sets that support it, Hauptwerk maps incoming MIDI Note-On velocity to (a) switch between multiple recorded attack/sustain sample layers (capturing slow vs. fast pallet opening), and/or (b) dynamically modulate pipe harmonic content, pitch, and amplitude during the attack phase [7]. Velocity response curves are configurable per manual, or can be disabled entirely [7].
* **Multi-Stage Releases & Re-strikes:** Modern high-end sample sets—notably **Sonus Paradisi** (24-bit / 96 kHz, 6–11 s samples)—record **three or more release layers** per pipe (staccato, medium, long) so brief notes do not trigger oversized cathedral tails, alongside multiple attack variations and sampled key/stop/blower noises [25]. Hauptwerk also supports loading alternate attacks for fast re-strikes and randomized round-robin attacks [7].
* **The Practical Caveat:** Because standard historic sample sets record single-velocity pipe speech, Sonus Paradisi explicitly advises disabling MIDI velocity sensitivity in Hauptwerk for most traditional organ sets to prevent unnatural piano-like volume swings unless the set was specifically programmed with velocity-layered attacks or key-noise scaling [25].
* **Wind & Swell Enclosure Models:** Hauptwerk includes real-time windchest pressure modeling (causing polyphonic wind sag/oscillation) and per-pipe swell box filters coupled to a **mechanical shutter inertia and linkage flexibility model**, damping abrupt pedal slams into realistic physical ramps [7].

#### 2.2 GrandOrgue (Open Source)
Inspecting GrandOrgue’s authoritative Organ Definition File (ODF) documentation (`grandorgue.xml`) reveals a remarkably explicit set of articulation hooks alongside notable legacy constraints [8]:
* **Attack Selection:** `Pipe999AttackVelocity` (0–127) selects attack samples by minimum Note-On velocity; `MinVelocityVolume` and `MaxVelocityVolume` (0–1000%, default 100%) linearly scale rank amplitude by velocity (primarily for harpsichord/percussive stops); and **`Pipe999MaxTimeSinceLastRelease`** (-1 to 100,000 ms) explicitly triggers alternate attack samples when a key is re-struck rapidly before the pipe/room has fully decayed [8].
* **Release Selection & Alignment:** `Pipe999MaxKeyPressTime` (-1 to 100,000 ms) selects short/medium/long release samples based on hold duration, crossfaded with `Pipe999ReleaseCrossfadeLength` (0–3,000 ms, or automatic phase-aligned crossfade) [8].
* **Tracker Delay:** GrandOrgue provides a cumulative `Tracker` delay spinner (in ms, cascading from organ to pipe level) to emulate mechanical/pneumatic action lag [8].
* **Key Limitations:** GrandOrgue’s `Enclosure` MIDI receive engine only supports **7-bit Control Change (`Bx`)** and **MSB-only (`0x06`, 7-bit) RPN/NRPN**—it lacks 14-bit CC and MIDI 2.0 support [8]. Its swell box DSP applies a linear fade of `AmpMinimumLevel`, `LowShelfAttenuationDb`, and `HighShelfAttenuationDb` between closed and open positions, with **no physical shutter inertia model** or nonlinear acoustic opening curve [8].

#### 2.3 Modartt Organteq 2 (Physical Modeling)
**Organteq 2** completely abandons audio samples in favor of real-time aeroacoustic equations modeling air-jet growth, labium impact, beating reeds, pipe body resonances, and 3D radiation into division boxes and room space [9]. Its decisive expressive advantage is **intrinsic non-repetition**: because pipe oscillation state, turbulence, and acoustic coupling evolve continuously, a repeated note never speaks identically twice—eliminating the "machine-gun effect" without gigabytes of round-robin layers [9]. Key, stop, and coupler mechanical noises are modeled alongside 3 assignable expression pedals and a 24-step configurable crescendo pedal [9]. However, Organteq adheres strictly to conventional binary organ keying for pipe volume, without continuous key-depth pallet throttling via MIDI 2.0 per-note controllers [9].

#### 2.4 Sweelinq and Commercial Digital Organs (Viscount, Rodgers)
* **Sweelinq** delivers fast-loading, cloud-distributed multi-sampled historical European organs with high-fidelity natural release tails, prioritizing turnkey usability over deep MIDI/continuous-key programmability.
* **Viscount (Physis / Physis Plus)** combines physical modeling with weighted "Tracker Touch" keyboards that simulate mechanical pluck feel [10]. Crucially, Viscount separates **pipe speech** from **MIDI velocity**: velocity curves (*Soft, Normal, Hard, Fixed*) primarily drive orchestral/MIDI voices, while a dedicated **"Tracker Touch"** parameter models subtle mechanical key-to-speech onset delays and transient behavior across divisions [10].
* **Rodgers** similarly provides velocity-sensitive manuals primarily for internal orchestral/Voice Palette stops and external MIDI modules, with selectable actuation points (high/fast trigger for organ pipes vs. velocity-tracking depth for orchestral voices) [11].

---

### 3. MIDI Protocols and Continuous Key-Position Sensing

#### 3.1 Legacy MIDI 1.0 Bottlenecks
Standard 5-pin DIN MIDI 1.0 (designed in 1981 at 31,250 baud) introduces four structural barriers for high-precision VPO expression:
1. **7-bit Quantization (0–127):** Velocity has only 127 non-zero steps, and standard CC swell pedals have 128 steps—too coarse for smooth expression swells in the high-sensitivity near-closed zone.
2. **Serial Chord Smear (~1 ms/message):** A 3-byte Note-On message takes **0.96 ms** over DIN MIDI (0.64 ms with Running Status). As Pykett emphasizes, striking a 10-note full-organ chord across manuals and pedal serializes into **~7–10 ms of artificial arpeggiation/latency** on legacy DIN links [12] (USB-MIDI mitigates wire bandwidth dramatically, down to <1 ms USB polling frames, though polling jitter remains unless hardware-timestamped).
3. **No Native Continuous Key Depth:** Standard MIDI 1.0 transmits only a discrete Note-On (with single velocity scalar), optional Polyphonic Aftertouch (`0xAn`, rarely implemented on organ consoles and usually only triggered *after* key-bed bottoming), and Note-Off (with release velocity rarely populated by hardware).
4. **MPE Workaround:** MIDI Polyphonic Expression (MPE) enables per-note pitch/pressure/timbre modulation over MIDI 1.0 by rotating each note onto its own MIDI channel (Channels 2–15), which conflicts awkwardly with multi-manual organ consoles that already map each manual and pedalboard to fixed MIDI channels and easily exceed 14 simultaneous notes across coupled divisions.

#### 3.2 MIDI 2.0 and the Universal MIDI Packet (UMP)
The finalized **MIDI 2.0 / UMP specification (`M2-104-UM v1.1.1`)**—now seeing accelerating adoption with standardized Profiles (as documented in the MIDI Association’s February 2026 update)—eliminates every single MIDI 1.0 expressive bottleneck [14][15]:

| Capability | MIDI 1.0 | MIDI 2.0 (UMP) | Relevance to Schwellwerk |
| :--- | :--- | :--- | :--- |
| **Packet Structure** | 8-bit byte stream | Fixed 32/64/96/128-bit **UMP** words [14][15] | Clean, zero-ambiguity parsing; carries both MIDI 1.0 and 2.0 natively. |
| **Channel Capacity** | 16 channels/port | **16 Groups × 16 Channels = 256 channels** [15] | Effortlessly addresses 5+ manuals, pedalboard, stops, pistons, and enclosures on one stream. |
| **Note-On / Note-Off Velocity** | 7-bit (128 levels) | **16-bit (65,536 levels)** [14][15] | Smooth continuous mapping to pallet opening velocity, release speed, and key-thump energy. |
| **Note-On Attributes** | None | **8-bit Attribute Type + 16-bit Data** [15] | Direct per-note micro-tuning, articulation tag, or initial strike-height metadata. |
| **Continuous Controllers (CC)** | 7-bit (or paired 14-bit) | **32-bit (4.29 billion levels)** [14][15] | Zero-zipper swell boxes, crescendo shoes, and continuous voicing controls. |
| **Per-Note Control** | Poly Aftertouch (7-bit) or MPE hack | **32-bit Per-Note Controllers** (Registered & Assignable) + **32-bit Per-Note Pitch Bend** + **32-bit Poly Pressure** [14][15] | **Direct continuous key-position $x_i(t)$ streaming per key** on a single channel with no MPE channel starvation! |
| **Timing & Jitter** | None (arrival-time only) | **Jitter Reduction (JR) Timestamps** (16-bit clock, 1/31250 s = 32 µs ticks) [15] | Decouples USB/OS transport jitter from audio-engine event scheduling! |
| **Discovery & Mapping** | Manual MIDI Learn | **MIDI-CI** (Profiles & Property Exchange) [14] | Automatic console plug-and-play mapping for manuals, stops, and swell pedals. |

#### 3.3 Hardware Key-Sensing Technologies & Continuous Key Position Kits
Hardware keybeds for VPOs have historically suffered from a major ergonomic flaw: popular synthetic rubber-dome organ manuals (e.g., standard Fatar TP/60LF-style elastomer contacts) place both the tactile "pluck" collapse and the electrical switch closure near the **bottom** of key travel, whereas a real mechanical tracker organ initiates pluck and achieves full pipe speech within the **first 2–3 mm (15–20%) of key travel** [16].

Modern contactless and continuous sensing technologies solve this and enable continuous key-depth measurement:
* **Hall-Effect Solid-State Sensors:** Attach a small rare-earth magnet to each key and read magnetic flux continuously via linear Hall-effect ICs.
  * **Pipe Organ Logic (POL)** builds Hall-effect keying systems for Hauptwerk consoles specifically engineered to replicate top-of-travel tracker switching (first 2–3 mm, 15–20% of stroke) with tight magnetic hysteresis (**0.2–0.3 mm**), velocity calculation, and software-defined **Second Touch** (for theatre organs) without extra switches [16].
  * **UHT (Organ Keyboard Handcraft, Germany)** manufactures premier wooden tracker-feel VPO manuals using wear-free Hall-effect contacts and adjustable mechanical magnetic pluck [17].
  * Outside organs, **Wooting** (Lekker Hall-effect gaming switches) proved that low-cost, high-rate continuous magnetic travel sensing with programmable actuation and Rapid Trigger is commercially viable at 1,000+ Hz scan rates.
* **Continuous Optical Sensors:** Use infrared emitter-detector pairs modulated by a graduated shutter/flag on each key.
  * **QRS PNOscan** tracks continuous vertical key position at **1,000 Hz** (1 ms resolution) without mechanical contact, outputting high-precision velocity, customizable trigger points, and continuous key-depth telemetry [18].
  * **Organ Works** optical keyswitch rails and **C. Bechstein VARIO** optical strips similarly eliminate contact bounce and mechanical wear [26].
* **Inductive Full-Motion Linear Sensors:**
  * **Azoteq Key Position Sensor Module** uses planar inductive coils (adapted from analog gaming keyboards) to output **high-resolution continuous key position-vs-time over SPI** throughout the full stroke, deriving instantaneous velocity, acceleration, programmable thresholds, and **polyphonic aftertouch from the same sensor** at no extra mechanical cost—explicitly targeting MPE and MIDI 2.0 Per-Note Controllers [19].
* **3D Expressive & Surface-Touch Keybeds:**
  * **Expressive E Osmose** provides continuous 3D (XYZ) key tracking—initial downward travel, pressurized aftertouch, and lateral pitch-bend wiggle—demonstrating how fluidly continuous depth control pairs with physically modeled acoustics [20].
  * **TouchKeys** (Dr. Andrew McPherson, Queen Mary University of London) retrofits sub-millimeter capacitive X/Y finger-position sensors onto key tops [27]. While surface X/Y touch is non-traditional for pipe organs, its high-speed OSC/MIDI streaming architecture provides a proven blueprint for handling continuous per-key gestures.
* *Note on "Mobius":* No documented commercial VPO continuous-key sensing kit named "Mobius" appears in public literature (the name refers to unrelated projects such as the *Mobius* audio looper, the *Infius Mobius MB-78* gesture keyboard, and a DIY MIDIbox contributor). Schwellwerk should target open protocols—**MIDI 2.0 Per-Note Controllers / 16-bit velocity**, **14-bit CC / MPE**, and an optional low-latency **USB-HID / OSC continuous-position stream**—covering Azoteq, PNOscan, POL, UHT, and DIY Teensy/STM32 Hall-effect boards.

#### 3.4 Driving a Virtual Pallet Model from Key Travel $x(t)$
When continuous key position $x(t) \in [0, 1]$ is available (at 500–2,000 Hz via MIDI 2.0 Per-Note Controller or direct USB/OSC), Schwellwerk can simulate a true mechanical action rather than a binary switch:
1. **Action Compliance & Pluck State Machine:** Model key-to-pallet displacement $y(t)$ with elastic stiffness $k_a$, damping $c_a$, pallet mass $m_p$, and pressure-dependent pluck force $F_{\text{pluck}}(P_{\text{chest}}, y)$ that decays exponentially once $y > 0$ (matching Woolley’s measurements of 10–40% pre-pluck flex and ~30 ms snap-open) [3]. On key return, include static friction deadband and aerodynamic suction snap-close at small $y$ [3].
2. **Groove Pressure ODE:** Drive a 1D lumped-parameter groove pressure $P_{\text{groove}}(t)$ (following Rucz/Angster/Miklós’s cavity-channel topology [6] and Pykett’s compressible-air dynamics [2]):
   $$C_{\text{groove}} \frac{d P_{\text{groove}}}{dt} = G_{\text{pallet}}(y) \sqrt{\max(0, P_{\text{chest}} - P_{\text{groove}})} - G_{\text{pipes}} \sqrt{P_{\text{groove}}}$$
   where $G_{\text{pallet}}(y)$ is the pallet aperture conductance, $G_{\text{pipes}}$ is the aggregate conductance of all drawn stops on that groove, and $P_{\text{chest}}(t)$ itself responds to a shared windchest/regulator ODE (producing natural polyphonic wind sag and Woolley’s release-wave coupling to subsequent notes [3]).
3. **Graceful Degradation for Standard MIDI Keyboards:** When only discrete MIDI 1.0/2.0 Note-On/Off arrives, synthesize a realistic key-motion trajectory $x(t)$ parameterized by Note-On velocity $v_{\text{on}}$ (with sensible defaults when $v_{\text{on}}$ is fixed at 64/127) and Note-Off velocity $v_{\text{off}}$, feeding the *exact same* pallet and groove ODE. Thus, every user—from a 1990s binary MIDI console to a 2026 MIDI 2.0 Azoteq/Hall-effect console—benefits from a unified physical front-end.

---

### 4. Swell Boxes, Expression Shoes, and Crescendo Pedals

#### 4.1 Acoustics of Real Swell Boxes
Colin Pykett’s two-part empirical study of real pipe organ swell boxes (2023) demolishes the misconception that a swell box acts like a hi-fi volume knob [13][28]:
* **Frequency-Dependent Low-Pass / Treble-Cut Filtering:** Solid wooden swell box walls transmit low frequencies readily while blocking high frequencies. At **~30 Hz** (bottom C of a 16' stop), a fully closed swell box produces **virtually zero attenuation** of the fundamental [13]. By contrast, at **~8 kHz** (top of a 2' rank), attenuation reaches **~35 dB** (a 56× pressure ratio) [13]. Pykett found a representative average $-3\text{ dB}$ corner frequency of **$f_c \approx 160\text{ Hz}$** (around tenor D♯/E on an 8' stop) when closed, meaning subjective loudness reduction is achieved primarily by attenuating *upper harmonics* [13].
* **Steeply Nonlinear Opening Curve:** Plotting relative SPL across normalized shutter opening $k \in [0, 1]$ ($k=0$ closed, $k=1$ fully open), Pykett measured an **abrupt jump in sound pressure—especially at high frequencies—between $k=0$ and $k=0.1$** (the first 10% of shutter travel), with diminishing incremental gain as the shutters approach fully open [13]. This extreme sensitivity near the closed position is musically prized (enabling dramatic *sfz* or subtle whisper-to-presence blooms), but it makes digital quantization artifacts painfully obvious right at the bottom of the pedal stroke!

#### 4.2 Shutter Mechanisms, Inertia, and MIDI Resolution
Real swell shutter linkages vary widely—from direct mechanical rods (instantaneous, continuously variable, finite wooden shutter inertia) to Robert Hope-Jones’s 1890s multi-stage electropneumatic contacts (still sold today as 16-stage Kimber Allen pedals), whiffle-tree pneumatic engines, and Henry Willis III / Aubrey Thompson-Allen’s 1930s "Infinite Speed and Gradation" velocity-servo system [28]. Heavy wooden louvers possess substantial rotational inertia; even slamming a mechanical shoe takes **~50–200 ms** for louvers to settle and acoustic energy inside the enclosure to diffract out [7][28].

This creates strict requirements for MIDI and DSP engineering:
1. **Why 7-bit CC Fails:** With only 128 steps across $[0, 1]$, the critical first 10% of shutter opening ($k \in [0, 0.1]$) contains only **~12 discrete MIDI values**. On a rich reed chorus (e.g., Swell 16'+8'+4' Trompette/Clairon) where high-frequency output jumps 15–20 dB across those 12 steps, each step represents a **>1.2 dB treble jump**—producing unmistakable zipper noise and tonal stepping.
2. **High-Resolution Input Hierarchy:** Schwellwerk must natively accept:
   * **MIDI 2.0 32-bit Control Change** (ultimate resolution, zero stepping) [14][15],
   * **MIDI 1.0 14-bit CC pairs** (MSB CC 0–31 paired with LSB CC 32–63 → **16,384 steps**, e.g. CC 11 + CC 43),
   * **Legacy 7-bit CC** (with high-order spline/physical smoothing so even legacy shoes sound seamless).
3. **Sensor Noise Rejection vs. Physical Shutter Inertia:** Potentiometers and analog Hall shoes exhibit 1–3 LSB ADC jitter. Rather than a crude moving average (which feels sluggish), Schwellwerk should separate:
   * **Input De-jittering:** A tiny adaptive deadband (e.g., 0.1–0.3% hysteresis) to eliminate stationary ADC chatter without impeding slow creeps.
   * **Physical Shutter Dynamics (2nd-Order Critically Damped / Lightly Underdamped Spring-Mass-Damper):** Model shutter angle $\theta(t)$ driven by target pedal position $u(t)$ with configurable inertia time constant $\tau \in [20\text{ ms}, 250\text{ ms}]$ (default ~80–120 ms for mechanical boxes; optional discrete 16-stage emulation for historic electro-pneumatic consoles). This simultaneously removes 7-bit zippering *and* reproduces the authentic physical weight and acoustic bloom of wooden louvers [7][13][28].
   * **Audio-Rate Filter Parameter Interpolation:** Update biquad/SVF or multi-band swell filter coefficients smoothly at audio rate (or 16–32 sample sub-blocks) using topology-preserving transforms (e.g., Zavalishin TPT/SVF) to guarantee zero zipper noise during rapid swells.

#### 4.3 Crescendo Pedals (*Rollschweller* / *Walze*)
Unlike an expression shoe, a crescendo pedal sequentially engages/disengages stops across discrete registration stages (typically 20–60 steps; Organteq uses 24 steps [9]). Poor digital implementations suffer from **stop chatter** when the organist’s foot hovers on a threshold boundary. Schwellwerk should enforce **per-stage spatial hysteresis** (e.g., engage stage $n$ at $u \ge u_n + \delta$, disengage at $u \le u_n - \delta$), support both **additive non-canceling ("blind") crescendo** (preserving hand-drawn stops, standard on American/English consoles) and **German *Walze* full-override modes**, and support optional smooth rotary inertia to prevent violent stop-action noise bursts during rapid sweeps.

---

### 5. Latency Budgets, Jitter, and Pipe Speech Times

#### 5.1 Real Pipe Organ Delays and Pipe Speech Times
Organists are uniquely accustomed to nonzero acoustic delays—a fact often misquoted to excuse sloppy VPO software latency. Understanding the exact breakdown of real-organ timing is vital:

1. **Action Transit Delay (Key Depression $\to$ Pallet Opening):**
   * **Mechanical Tracker Action:** **~5–20 ms** key-to-pallet transit (near-instantaneous mechanically, with ~30 ms total pallet opening sweep) [3].
   * **Electro-Pneumatic Action:** **~50–100 ms** (electromagnet actuation + primary valve + pneumatic pouch exhaust) [29].
   * **Tubular-Pneumatic Action:** **~100–500+ ms** (pressure wave traversing long lead tubing at $\le 343\text{ m/s}$ plus pouch inflation/exhaust) [29].
2. **Acoustic Propagation Delay (Pipe $\to$ Organist’s Ears):** At $c \approx 343\text{ m/s}$ (**~2.92 ms/m**), pipes located 10–15 meters away in a cathedral introduce **29–44 ms** of pure acoustic flight time.
3. **Intrinsic Pipe Speech Time (Wind Entry $\to$ Steady-State Tone):** Pipe onset duration scales inversely with frequency (proportional to oscillation period $T = 1/f_0$ and resonator air volume) and strongly depends on pipe family and voicing [1][2]:
   * **Treble flues (`2'`, `1'`, high `4'`):** **5–20 ms** (nearly instantaneous).
   * **Mid-range / Unison `8'` Principals & Flutes (C4–C2, 261.6–65.4 Hz, $T = 3.8\text{–}15.3\text{ ms}$):** **30–60 ms** (strings like Salicional/Viola da Gamba often slightly slower and gentler; chorus reeds like `8'` Trompette punchier due to immediate tongue beating).
   * **Bass `16'` Ranks (C1 = 32.7 Hz, $T = 30.6\text{ ms}$):** **80–120+ ms**.
   * **Sub-bass `32'` Ranks (C0 = 16.35 Hz, $T = 61.2\text{ ms}$):** **150–300+ ms** (requiring multiple 61 ms cycles to establish standing waves).

#### 5.2 Psychoacoustic Tolerance: Why Jitter Kills Musicality
If a cathedral organ has 40 ms of acoustic flight time and 100 ms of 16' pipe speech, why do organists complain bitterly when a VPO has 25 ms of audio buffer latency?

Two landmark psychoacoustic findings explain this completely:
* **Wessel & Wright (2002) Control Intimacy Standard:** In *Computer Music Journal*, David Wessel and Matthew Wright established the NIME benchmark for intimate digital musical instruments: **<10 ms total action-to-sound latency** and **<1 ms latency jitter (variance)** [21].
* **Jack, Mehrabi, Stockman & McPherson (2018, *Music Perception*):** Testing musicians across controlled fixed delays (0, 10, 20 ms) and jittered conditions (e.g., $10\text{ ms} \pm 3\text{ ms}$), the authors proved that **even $\pm 3\text{ ms}$ of temporal jitter significantly degrades perceived instrument quality and rhythmic stability**, even when performers cannot consciously diagnose the cause [22].
* **Tactile-Auditory Consistency and Early Cues:** On a real organ, *mechanical key/tracker noise* arrives in **<1–2 ms**, *treble/mixture pipes* speak in **5–20 ms**, and every delay is **physically deterministic (zero software jitter)** and spatially coherent with the room. In a VPO with a large audio buffer (e.g., 512 samples @ 48 kHz = 10.67 ms buffer + 10.67 ms jitter if MIDI events are quantized to buffer boundaries!) plus 5-pin DIN MIDI serialization (up to 10 ms on full chords [12]), *everything*—including key noise and treble pipes—suffers unpredictable, non-physical smear. Even Colin Pykett’s generous **50 ms worst-case ceiling** (benchmarked against a good electro-pneumatic action) required him to keep *software/console overhead under 5 ms* and abandon DIN MIDI in favor of direct console scanning [12].

#### 5.3 End-to-End VPO Latency & Jitter Budget Target for Schwellwerk

| Pipeline Stage | Typical Legacy VPO (DIN MIDI + Large Buffer) | Schwellwerk Target (USB/MIDI 2.0 + Sample-Accurate Engine) | Notes |
| :--- | :--- | :--- | :--- |
| **1. Hardware Key Scan & Debounce** | 2–5 ms (matrix scan + debounce) | **0.5–1.0 ms** (1–2 kHz Hall/optical/inductive scan) | Contactless sensors eliminate mechanical bounce debounce delay. |
| **2. Transport (Console $\to$ Host)** | 1–10 ms (DIN MIDI chord smear) | **0.25–1.0 ms** (USB-MIDI 2.0 UMP w/ JR timestamps) | MIDI 2.0 JR timestamps (32 µs ticks) eliminate USB polling jitter [15]. |
| **3. OS & Driver Scheduling** | 1–4 ms (un-timestamped) | **<0.5 ms jitter** (kernel/CoreAudio/ALSA/ASIO timestamps) | Events placed at exact **sample-accurate offsets** inside audio block! |
| **4. Audio Engine DSP Buffer** | 5.3–21.3 ms (256–1024 smp @ 48 kHz) | **1.33–2.67 ms** (64–128 smp @ 48 kHz; or 128 @ 96 kHz) | Convolution reverb runs zero-latency partitioned (uniform/non-uniform FFT). |
| **5. DAC + Monitor Air Path** | 1.5–4.0 ms (DAC + 1 m to ears ≈ 2.9 ms) | **1.0–3.5 ms** (low-latency DAC + headphones/nearfield) | Room speaker distance adds 2.9 ms/m naturally. |
| **Total System Overhead** | **11–44 ms (high jitter ±5–10 ms)** | **~3.5–8.5 ms (jitter <0.5 ms)** | Well under Wessel & Wright’s 10 ms / 1 ms gold standard [21][22]. |

*(Note: Authentic pipe speech times embedded in samples or physical models, plus optional per-division historical action/distance delays, sit cleanly **on top** of this ultra-tight deterministic engine floor—never muddled by random OS/MIDI jitter.)*

---

## Implications for Schwellwerk

To achieve a genuine 10× leap in musical expressiveness, realism, and usability over Hauptwerk and GrandOrgue, Schwellwerk should adopt the following architectural pillars:

### 1. Unified Physical Action Front-End (Virtual Pallet & Groove Model)
Instead of mapping MIDI Note-On directly to `trigger_sample()`, route every manual/pedal input through a lightweight per-note **Virtual Action & Groove Solver** running at control rate (e.g., 1–2 kHz or per 32-sample sub-block):
* **Three Input Tiers, One Model:**
  * *Tier A (Continuous Position Keybeds — MIDI 2.0 Per-Note Controller / Azoteq / PNOscan / Hall-effect USB-HID):* Feeds live key position $x(t)$ directly into the compliant-action + pluck + groove-pressure ODE. Supports authentic top-of-travel actuation (configurable 10–25% depth), slow feathering, deliberate half-depression (throttled wind / flat, soft speech), and single-sensor theatre-organ Second Touch.
  * *Tier B (Velocity-Sensitive Keyboards — MIDI 1.0 7-bit or MIDI 2.0 16-bit Note-On/Off velocity):* Generates a physically parameterized $x(t)$ ramp from $v_{\text{on}}$ and $v_{\text{off}}$, preserving pluck-normalized realism (avoiding fake piano loudness curves!) while still differentiating finger-on-key vs. struck-from-above attacks and modulating mechanical key/tracker noise authentically.
  * *Tier C (Binary Organ Keyboards — fixed velocity):* Uses realistic default mechanical opening/closing profiles with subtle stochastic micro-variation and full wind-system coupling.
* **Coupled Wind-System Feedback:** Connect groove conductances to the division windchest/regulator ODE so that releasing Note $A$ sends a physical pressure ripple that organically colors the speech of overlapping or immediately following Note $B$ (reproducing Woolley’s and GOArt’s measured wind-coupling effects) [3].

### 2. Hybrid Transient & Articulation Rendering (Beyond Static Sample Switching)
Whether Schwellwerk plays back recorded samples, hybrid sample+model voices, or pure physical models:
* **PRT-Driven Attack Shaping:** Use the groove pressure rise time (PRT) from the virtual pallet model to (a) interpolate/select among multi-attack recordings when available, and/or (b) apply subtle, physically grounded real-time DSP transient shaping (precursor/chiff transient EQ boost/attenuation, subtle onset pitch-bend trajectory, and controlled envelope shaping) when only single-attack samples exist—with a clear **"Historical Authenticity" vs. "Extended Expression"** toggle so purists get strictly realistic tracker constraints while contemporary/experimental performers can unlock full half-depressed pipe starvation and Le Caine-style expressive touches!
* **First-Class Repeated-Note (Re-strike) & Release Physics:**
  * Track per-pipe residual excitation state $E_{\text{pipe}}(t)$ and groove evacuation state $P_{\text{groove}}(t)$. When a key is re-struck before the pipe and groove fully settle, smoothly cross-blend into a **hot-restrike attack** (inspired by GrandOrgue’s `MaxTimeSinceLastRelease` [8], but continuous rather than binary) and phase-align release-to-attack transitions to eliminate clicks and machine-gun repetition.
  * Support **continuous hold-time release scaling** (interpolating short/medium/long release layers continuously rather than jumping harshly at discrete ms thresholds) plus optional **termination pitch-droop DSP** modulated by release rate on small flue pipes [2].
  * Separate **mechanical key/action noises** cleanly from pipe audio so strike velocity and release velocity always drive realistic, spatially localized console acoustics even when pipe speech stays true to real tracker physics [3].

### 3. Native MIDI 2.0 (UMP) Engine with Seamless Legacy Support
* Build the internal event bus natively around **MIDI 2.0 UMP semantics**: 16-bit velocities, 32-bit continuous controllers, 32-bit Per-Note Controllers, 256 logical channels (16 Groups × 16 Channels), and **sample-accurate event scheduling** using MIDI 2.0 Jitter Reduction timestamps (or host audio-callback timestamps for MIDI 1.0/USB) [14][15].
* Implement **MIDI-CI Discovery & Property Exchange** so future MIDI 2.0 organ consoles auto-map manuals, pedalboards, stops, pistons, and expression shoes with zero manual MIDI-Learn friction [14].
* Automatically detect and fuse **14-bit MIDI 1.0 CC pairs** (MSB CC $n$ + LSB CC $n+32$) with timeout fallback to 7-bit CC, eliminating manual bit-depth configuration.

### 4. Physically Modeled Swell Boxes & Hysteretic Crescendo Pedals
* **Acoustic Swell Filter:** Replace naive volume faders and static linear shelves with a calibrated **nonlinear acoustic swell model** matching Pykett’s empirical measurements [13]: minimal attenuation below ~80 Hz, steep treble attenuation up to ~30–35 dB at 8 kHz with $f_c \approx 160\text{ Hz}$, and a physically accurate nonlinear opening transfer curve (steepest sensitivity across $k \in [0, 0.15]$), customizable per organ style (thick Romantic English/French boxes vs. thin Baroque enclosures).
* **Second-Order Shutter Inertia + De-jitter:** Pass incoming swell coordinates (32-bit, 14-bit, or 7-bit) through an adaptive micro-deadband into a **critically damped 2nd-order mechanical shutter ODE** (configurable time constant, plus optional vintage 16-stage electro-pneumatic step mode) driving audio-rate Zavalishin TPT filters—guaranteeing zero zipper noise even on 7-bit pedals!
* **Smart Crescendo Engine:** Implement configurable spatial hysteresis per stage, blind (additive) vs. *Walze* (override) modes, and rate-limited stop-noise debouncing.

### 5. Hard Real-Time Latency & Zero-Jitter Guarantee
* Enforce **sample-accurate MIDI event placement** inside every audio buffer (never quantizing note-ons to block boundaries!). Even at a 128-sample buffer (2.67 ms @ 48 kHz), sample-accurate placement collapses engine scheduling jitter from $\pm 1.33\text{ ms}$ down to **<0.02 ms**.
* Use **zero-latency partitioned convolution** for room impulse responses so cathedral acoustics add *zero* algorithmic buffering latency.
* Expose an explicit **"Latency & Action Inspector"** in the UI displaying measured hardware/buffer latency alongside configurable, physically deterministic historical action delays (Tracker / Electro-Pneumatic / Tubular-Pneumatic) and pipe-distance propagation delays—giving organists total transparency and effortless playability.

---

## Open Questions

1. **Perceptual Thresholds for Continuous Key-Depth Pallet Throttling:** While Woolley showed direct transient control is minimal during normal tempo playing on typical slider chests [3], how much continuous key-depth modulation (via Hall-effect/Azoteq sensors) do concert organists *prefer* in a VPO—strict physical fidelity (snapping past pluck) or slightly broadened "hyper-tracker" controllability? Controlled blind A/B listening and playing tests with professional organists are needed.
2. **Standardizing Continuous Key-Position Streaming Beyond MIDI 2.0:** Until MIDI 2.0 Per-Note Controller keybeds are widespread among organ hardware makers (UHT, Pipe Organ Logic, MidiWorks), should Schwellwerk define and open-source a lightweight **USB-HID / MIDI 2.0 UMP reference firmware** (e.g., for Teensy 4.1 / STM32 + linear Hall-effect arrays) to bootstrap an open continuous-sensing organ console ecosystem?
3. **Sample-Based vs. Hybrid Pipe-Speech Modulation:** On legacy single-attack sample sets (e.g., imported GrandOrgue ODFs), how far can real-time DSP (transient/steady-state separation, phase-vocoder or sinusoidal+noise decomposition of the first 50–150 ms) convincingly modulate chiff and pressure-rise softness without introducing metallic or phase-smearing artifacts?
4. **Swell Box Spatialization & Direct-vs-Reverberant Ratio:** When a swell box closes, it attenuates *direct* sound and alters the direct-to-reverberant balance and radiation pattern differently than a simple inline low-pass filter before convolution reverb. How much extra realism does routing an enclosure’s closed-box leakage through distinct early-reflection / diffuse-field taps add relative to CPU cost?
5. **Release-Velocity Hardware Availability:** Very few organ manuals currently transmit MIDI Note-Off velocity. How should Schwellwerk calibrate its default release-profile model when `v_off` is absent versus present, and can rapid key-return dynamics on continuous-position sensors accurately replicate Bernoulli pallet snap-close without feeling artificially sluggish?

---

## Sources

1. A. W. Nolle & T. L. Finch, *"Starting transients of flue organ pipes in relation to pressure rise time,"* The Journal of the Acoustical Society of America (JASA), Vol. 91, No. 4, pp. 2190–2202 (April 1992). https://pubs.aip.org/asa/jasa/article/91/4/2190/663246/Starting-transients-of-flue-organ-pipes-in
2. Colin E. Pykett, *"Touch Sensitivity and Transient Effects in Mechanical Action Organs,"* Organists' Review (Nov. 1996; revised Dec. 2009). http://www.colinpykett.org.uk/touchsens.htm
3. Alan G. Woolley, *"The Organ: A Dangerously Inexpressive Musical Instrument?"* The Diapason (Oct. 2013, based on ISMA 2010 & Acoustics 2012 studies with Univ. of Edinburgh, GOArt, and Eastman School of Music). https://www.thediapason.com/content/organ-dangerously-inexpressive-musical-instrument
4. Alan G. Woolley, *"The Physical Characteristics of Mechanical Pipe Organ Actions and how they Affect Musical Performance,"* PhD Thesis, University of Edinburgh (2006). https://www.acoustics.ed.ac.uk/wp-content/uploads/Theses/Woolley_Alan__PhDThesis_UniversityOfEdinburgh_2006.pdf
5. Judit Angster, Péter Rucz & András Miklós, *"Acoustics of Organ Pipes and Future Trends in the Research,"* Acoustics Today, Vol. 13, Issue 1, pp. 12–20 (2017). https://acousticstoday.org/wp-content/uploads/2021/08/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf
6. Acta Acustica (EDP Sciences), *"From bellows to pipe foot: experimental and lumped-parameter analysis of steady-state and transient pressure in a flue organ wind system"* (2026, aacus260078). https://acta-acustica.edpsciences.org/articles/aacus/pdf/2026/01/aacus260078.pdf
7. Milan Digital Audio, *"Hauptwerk Version 6 Features Data Book"* (MIL-091, Nov. 2020) and *Hauptwerk Installation and User Guide* (2022). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf
8. GrandOrgue Project, *"GrandOrgue Official Help & Organ Definition File (ODF) Specification"* (`help/grandorgue.xml`, GitHub repository). https://raw.githubusercontent.com/GrandOrgue/grandorgue/master/help/grandorgue.xml
9. Modartt, *"Organteq 2 Features: Pipes, Stops & Console (Physical Modelling)."* https://www.modartt.com/organteq_features
10. Viscount International, *"Physis Reference Manual (EN v1.17)"* — Tracker Touch and Keyboard Velocity documentation. https://www.viscountinstruments.com/img/PhysisEU_ReferenceManual-EN-v117-9.pdf
11. Rodgers Instruments, *"Imagine 235 Owner's Manual"* — Keyboard Velocity and Expression Controls. https://www.rodgersinstruments.com/uploads/1903008_B00_Imagine-235_OM1.pdf
12. Colin E. Pykett, *"Console Scanning, MIDI and PIC Microcontrollers for Virtual Pipe Organs"* (May 2012). http://www.colinpykett.org.uk/picscannermidi.htm
13. Colin E. Pykett, *"Swell Boxes and Swell Pedals — Part 1: Their Effect on Organ Pipe Sounds"* (Sept./Dec. 2023). http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm
14. The MIDI Association, *"The State of MIDI 2.0: High-Resolution Performance and the Rise of Profiles — Update Feb, 2026."* https://midi.org/the-state-of-midi-2-0-high-resolution-performance-and-the-rise-of-profiles-update-feb-2026
15. MIDI Association & AMEI, *"Universal MIDI Packet (UMP) Format and MIDI 2.0 Protocol Specification (M2-104-UM v1.1.1)."* https://amei.or.jp/midistandardcommittee/MIDI2.0/MIDI2.0-DOCS/M2-104-UM_v1-1-1_UMP_and_MIDI_2-0_Protocol_Specification.pdf
16. Pipe Organ Logic, *"Key Switching System — Hall Effect Tracker-Action Emulation & Second Touch."* https://pipeorganlogic.com/resources.html
17. UHT Organ Keyboard Handcraft, *"High-Precision Wooden Organ Keyboards with Contactless Hall Sensors."* https://www.uht-keyboards.com/en-us/
18. QRS Music Technologies, *"PNOscan Continuous Optical Key Sensing System."* http://www.qrsmusic.com/PNOScan.php
19. Azoteq (Pty) Ltd, *"Azoteq Full Motion Key Position Sensor Module (Inductive Linear Key Sensing for MPE / MIDI 2.0)."* https://www.azoteq.com/product/azoteq-key-position-sensor-module/
20. Expressive E, *"Osmose — 3D Continuous Expressive Keybed."* https://www.expressivee.com/2-osmose
21. David Wessel & Matthew Wright, *"Problems and Prospects for Intimate Musical Control of Computers,"* Computer Music Journal, Vol. 26, No. 3, pp. 11–22 (2002); cited and evaluated in [22]. https://online.ucpress.edu/mp/article/36/1/109/92063/Action-sound-Latency-and-the-Perceived-Quality-of
22. Robert H. Jack, Adib Mehrabi, Tony Stockman & Andrew McPherson, *"Action-Sound Latency and the Perceived Quality of Digital Musical Instruments: Comparing Professional Percussionists and Amateur Musicians,"* Music Perception, Vol. 36, No. 1, pp. 109–128 (Sept. 2018). https://online.ucpress.edu/mp/article/36/1/109/92063/Action-sound-Latency-and-the-Perceived-Quality-of
23. Alan G. Woolley, *"Mechanical Pipe Organ Actions"* (Proceedings of CFA/DAGA 2004, Strasbourg, paper 000168). https://www2.conforg.fr/cfadaga2004/cdrom/data/procs/articles/000168.pdf
24. Hugh Le Caine Archive (National Research Council of Canada), *"Touch Sensitive Organ (1952–1957)."* https://www.hughlecaine.com/en/tsorgan.html
25. Sonus Paradisi, *"Sampling Process — 24-bit/96 kHz Multi-Release & Action Noise Recording Methodology."* https://www.sonusparadisi.cz/en/features-51/samplingprocess.html
26. Organ Works, *"Optical Keyswitch Boards for Virtual Pipe Organs."* https://www.organworks.com/index.php/products/hardware?set_article=keyboard-products&prod=optical-keyswitch-boards-4
27. Andrew McPherson, *"TouchKeys User Manual v0.2 — Capacitive Multi-Touch Keyboard Sensing."* https://andrewmcpherson.org/instrumentslab-data/data/andrew/touchkeys_manual_0.2.pdf
28. Colin E. Pykett, *"Swell Boxes and Swell Pedals — Part 2: Mechanisms"* (Dec. 2023). http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part2.htm
29. Colin E. Pykett, *"The Physics of Organ Actions."* http://www.colinpykett.org.uk/the_physics_of_organ_actions.htm
