# 01 — How a Real Pipe Organ Works, End to End

Research for Schwellwerk (VPO). Scope: the physical anatomy of a pipe organ, with each component's effect on sound flagged for modelling. Citations appear as [n] and resolve to the Sources list at the end. Items marked **(background, unverified)** come from general organ-building knowledge that I did not confirm against a source during this session; treat them as leads, not facts.

---

## 1. Summary

A pipe organ is a chain of four subsystems, and each one changes the sound:

1. **Wind supply**: blower → reservoir (pressure regulator) → wind trunks → windchest. Its job is steady pressure; its imperfections are audible and, in old instruments, prized.
2. **Key action**: how a key's motion reaches the valve (pallet) that admits wind to a note. Mechanical, pneumatic or electric. The action controls attack, touch and timing.
3. **Stop action**: how a stop control decides which ranks may speak. Slider chests, pitman chests, unit chests, relay switching. This layer decides which pipes sound for a given note.
4. **Sound generation**: the pipes (flue or reed), their scale, material, cut-up, nicks and voicing, plus enclosures (swell box), tremulants and percussive accessories.

Layered on top are the **routing and state layers**: couplers (which divisions play which keys), unification and extension (one rank serving many stops), mixtures (compound ranks whose composition changes across the keyboard), the combination action (stored registrations) and crescendo devices.

The core conclusion for Schwellwerk is that **an organ's sound depends on shared air**. Pipes on one tremulated wind line beat in phase [29]. Pipes sharing a key channel blend differently from pipes on independent valves [35]. Wind pressure sets both pitch and attack [25][26]. A VPO that treats each note and stop as an independent voice will miss most of what makes an organ sound like an organ. The highest-value modelling targets are: the wind system as a coupled network; per-note key-channel topology; pressure-dependent pipe speech; the enclosure's frequency-dependent filtering; and mixture composition with its deliberately "wrong" tuning.

---

## 2. Detailed Findings

### 2.1 Wind supply

**Blower.** Modern blowers are rotary fans driven by electric motors [18]. Historically, organs were hand-blown by bellows operators, and the physics of manual blowing capped practical pressure. Pykett estimates that a blower sustaining about 200 W must empty a 0.3 m bellows stroke roughly once a second, and that a horizontal reservoir needs about 25.4 kg/m² of loading per inch of water [20].

**Pressure.** Pressure is a water column in inches (or millimetres). Craftsman gives 249.09 Pa per inch of water (conventional) and 9.80665 Pa per mm of water [5]. Typical values vary widely:
- "Three or four inches" is typical for a modest tracker organ [58].
- 2 inches is low; 4–5 inches is common; above 10 inches is high; a few stops are voiced at 100 inches [56].
- Pykett notes that most church organs "made do with about 3 inches", while some 19th-century instruments claimed far more [20].

Pressure is not one number per organ. Divisions and stop families run at different pressures; some reed stops are voiced for much higher pressure than the flues [69]. A VPO needs pressure per chest or division.

**Reservoir / regulator.** The reservoir stores wind and sets pressure. In traditional designs, weights or springs on a lid set pressure; the lid falls as wind leaves and the blower refills it [16]. A reservoir that is too small for a chord underwinds: the chord draws air faster than the reservoir can refill, and pressure drops [16][69]. Chords therefore cause pitch and level to sag [69].

**Schwimmer.** A quick-acting regulator built into the bottom of a windchest [18][30]. Pykett describes schwimmers with "small valves with a rapid response" that can make wind so steady the tremulant must be disabled [30]. Fisk argued against them on sonic grounds: they remove the natural unsteadiness that gives old organs their character and "upset the speech characteristic of the pipes" [36].

**Concussion bellows.** A small auxiliary bellows, spring-loaded, that damps pressure transients [57]. Its spring must match system pressure or it sits fully open or closed and does nothing (a practical note from a builder's video [90]).

**Wind trunks and ducts.** Fisk's key observation: opening a pallet produces a brief negative pressure pulse at the chest; closing produces a positive one. Their size depends on the duct length and cross-section relative to the pallet box. A long, narrow duct feeding a large chest box produces audible repercussions [36]. Fisk estimated that a duct about one foot square and thirty feet long would have a natural frequency low enough not to disturb the listener; he admits he never verified this [36]. This is one of the few sources that quantifies wind-line resonance.

**Deliberate instability.** Fisk treats the pulses and "lipping" of old wind as musically essential [36]. Pykett notes that unsteadiness in the wind can be "accidental or encouraged" and that resonances can occur in the supply [30].

**Failure modes.** Leaks reduce pressure and starve pipes [56]. Ciphers are valves that stay open; a pipe then speaks continuously. Causes are dirt and worn magnet armatures, more rarely valve damage [7].

### 2.2 Windchests

The windchest holds wind under pressure and routes it to pipes [1]. Main families:

**Slider chest (Schleiflade).** Pallets are key-driven; sliders are stop-driven. Each pipe foot sits over a hole that is open only when both its note's pallet and its stop's slider are open [2][89]. This is the oldest form in common use [43]. Wind from a note's pallet fans out along a note channel to every stop on that note, so all stops on a note share one valve and attack together [1]. Mixture ranks on slider chests need a common channel per note to blend well [35].

**Pitman chest.** The dominant modern electro-pneumatic design [13]. The key channel is an enclosed conduit serving every pipe of one note. Stop channels run perpendicular to it, one per stop. Each stop channel holds one pitman per note; the pitman is a small cylinder with a leather pad that decides whether the note's wind can reach a given pipe [3][13]. Drawing a stop raises its pitman and opens the route; pressing a key releases wind from the key channel, the pouch collapses, and the pallet opens [13].

**Unit, duplex and offset chests.** Each pipe, or each rank, gets its own magnet and valve, and switching or relays choose what sounds. Offset chests are single-stop chests, often for large pedal pipes; unit and duplexed chests use switching instead of internal pitmans [13]. Unification is one rank serving several stops, and a unit action lets a rank play at more than one pitch or on more than one keyboard [1][15].

**Universal (Austin) chest.** Wind is fed directly from a main chamber, without channels or sliders [18].

**Spring, cone-valve and other chests.** The Wikipedia stop article lists spring chest, cone-valve chest (Kegellade) and pitman chest as the other common designs [43]. The German Kegellade has a conical valve per pipe [73].

**Expansion chambers and key chambers.** This is an under-appreciated sonic lever. Lawrence Phelps found that an expansion chamber between valve hole and pipe foot lets the languid sit higher, easing speech and avoiding "gulping"; he judged it about 10% extra cost per stop [35]. He also found that pipes sharing a common key channel "were more pliable and sound together in finer cohesion" than pipes on independent valve holes [35]. He argues the ranks of one mixture note should share one large channel [35]. These are a builder's claims, not controlled measurements, but they point at a concrete acoustic object to model.

**Chest reality.** Craftsman's own guidance says the route wind takes "has to be read from the instrument in front of you" [1]. There is no single universal chest; the VPO must support several.

### 2.3 Key action

Key action carries the key to the pallet [4]. Three families:

**Mechanical (tracker) action.** The key pulls a tracker (a rod pulling) or pushes a sticker. Backfalls reverse direction; rollers on a roller board move motion sideways; squares change direction [14][18]. Mechanical action lets the player control pallet speed, which shapes the attack. Fisk and Phelps both treat this responsiveness as essential [35][36]. Pykett notes that "a few very responsive mechanical actions" let the player influence the transient shape [30].

**Pneumatic (tubular/pneumatic) action.** Key motion is carried by air pressure, through lead tubes or pneumatic motors. Tubular-pneumatic action preceded electro-pneumatic action [40].

**Electro-pneumatic and electro-mechanical (direct electric).** A key closes a circuit; a magnet energises; wind pressure carries the motion to the pallet [40][3]. In electro-pneumatic action the magnet releases a small valve that drives a larger pneumatic pouch [40]. In electro-mechanical action the magnet opens the pallet directly [18]. Electro-pneumatic action allows the console to be physically detached from the organ [40].

Sonic consequence: with electro-pneumatic action the attack timing is set by the chest, not by finger speed. Pykett: "a pipe sits on its wind in the manner fixed once and for all by the organ builder" [30]. Mechanical action lets key velocity shape the transient.

**Key-to-sound latency.** I did not find a sourced measurement of key-to-speech delay for any action type. See §4.

### 2.4 Stop action and stop controls

The stop control operates a stop channel (pitman chest) or a slider (slider chest). It can be mechanical, electro-pneumatic or fully electric [3][18]. A stop control has no sonic character of its own; it is routing.

**Divided stops.** Two controls cover the lower and upper compass [18]. **Half stops** cover only the upper octaves [18].

**Unification and extension.** Unification lets one rank serve several stops; an 8′ Gedeckt may also be available at 4′, so playing both sounds two pipes per key, the played pipe and the one an octave above [43][15]. Extension adds pipes at the ends of a rank so it can be borrowed by stops at other pitches [43][15]. Pykett identifies the costs: derived mutation ranks are tempered and so beat against themselves; extension ranks cannot be scaled or regulated independently; and "a pipe on an extended rank can only be used once" [23]. For a VPO, unification and extension are routing tables that map many stops to one sound source per note.

### 2.5 Couplers

A coupler is "a mechanical, electric, or electronic device that permits the keys of one manual to play the stops of another manual or division" [18]. Types:

- **Unison (straight/divisional) couplers** pass each note to another division at the same pitch [60].
- **Transposing couplers** couple at an octave, e.g. Swell to Great Octave [60].
- **Intra-divisional couplers** act within one division: Sub Octave (adds notes an octave below), Octave (adds an octave above) and Superoctave [60][61].
- **Unison Off** is an inhibitor. It removes the division's unison-pitch sound, leaving sub- or super-octave ranks [61][62]. Its effect is to eliminate the 8′ and leave only the 16′ [61].
- **Forward (forwarding) couplers** link coupled divisions together [63] (video, not fully read).

Mechanical couplers have a visible side-effect: on many mechanical-action organs the couplers physically move the keys of the coupled manual [85]. This is a cue, not a sound.

**Electric coupling is not trivial.** Pykett explains that wiring each key contact to the note an octave above does not work. In electromechanical actions an octave coupler needs a coupler relay: all key switches ganged mechanically and driven by one electromagnet [31]. Inter-divisional couplers need more switching again [31]. A VPO coupler must handle octave and suboctave transposition, unison-off inhibition and forwarding without double-counting notes.

### 2.6 Manuals and divisions

A division is a set of ranks on one or more chests, played from one keyboard [18]. Names are national and historical.

- **Great / Hauptwerk / Grand-Orgue**: the main division, carrying the principal chorus [18][73]. The Hauptwerk is "in front of and above the player" in German organs [87].
- **Positive / Positiv / Positif**: a secondary division, unenclosed, often smaller in scale and higher in pitch than the Great [18].
- **Rückpositiv / Positif de dos / Chair / Choir**: a division behind the player. The Rückpositiv stands "behind on the gallery railing" [18][87]. In Erfurt the former Rückpositiv is played by the highest manual [71].
- **Brustwerk**: a division at the console's height, above the console [70].
- **Oberwerk**: the top division of the case, "over work"; in large North German organs it often mirrors the Hauptwerk [70][72].
- **Schwellwerk / Swell / Récit**: an enclosed division behind shutters [18][41][72].
- **Pedal / Pédale**: the pedal division [74].
- **Kronwerk**: the topmost division in some large instruments [70].
- **Echowerk / Fernwerk**: echo or distant divisions, Romantic in origin [72].
- **Solo / Bombarde**: an enclosed, high-pressure division for solo stops [18][74].

**Schwellwerk** is simply the German name for the swell division; the name designates an enclosed division with its own shutters [72].

### 2.7 Ranks, stops, mixtures and mutations

A **rank** is a set of pipes of one tonal design, one per note [18]. A **stop** is one or more ranks under one control [18]. Pitches are given as footage: an 8′ open pipe sounds unison pitch [37]. A closed pipe of the same length sounds an octave lower [37]. Reed pipes are labelled by the open pipe they match in pitch [37].

**Mixtures.** A mixture is a compound stop with several ranks per key, tuned to octave and fifth overtones [39][23]. Its composition is written as intervals: a 3-rank quint mixture at bottom C might be 15.19.22, meaning pipes two octaves, an octave plus a fifth, and three octaves above bottom C [23]. All mixtures converge at the top of the compass because pipes would become too small; their differences lie in starting composition, rank count and break pattern [23].

**Breaks.** A break is where a higher rank drops an octave (or fifth). Breaks reduce pipe size and reinforce the bass [39][23]. A real example, Fourniture IV–VII, changes at C#2, C#14, C#26, C#38 and C#50 [39].

**Tuning (the sonically important bit).** Each quint rank is tuned to the natural harmonic series, not to equal temperament, so it cannot match the tempered unison stops [23]. In an organ at A440 in equal temperament, a 12th rank tuned to 1320 Hz beats about 1.5 Hz against the tempered E at 1318.5 Hz [23]. Pykett calls this "some of the richness and 'shimmer'" a quint mixture provides [23]. A tierce rank (the 5th harmonic, a 17th above unison) beats about 5.2 Hz against a tempered 8′ and is, in his view, "unpleasant" [23]. A harmonics mixture with a 21st rank is 131 cents flat to equal temperament [23]. A VPO needs per-rank tuning modes.

**Mixture scaling.** Quint mixtures use principal-type scales; narrower pipes inject too many upper harmonics near audibility [23]. Pedal mixtures often avoid breaks because their pitches are lower [23].

**Mutations.** A mutation sounds a pitch other than the unison or octave. A Nazard sounds g′ when c is played [18]. A Tierce at 1⅗′ sounds E28 when C1 is played [88]. Mutations use the same routing logic as unification.

**Cornet and Sesquialtera.** A cornet is a compound stop of wide-scaled pipes sounding 8′, 4′, 2⅔′, 2′ and 1⅗′, usually from middle C upward [18]. A Sesquialtera was originally a two-rank tierce mixture of 12th and tierce [23].

**Carillon.** The French carillon is a mixture-type stop that may add ranks without breaks in one instrument and break in another [12]. Read the rank count and composition for each instrument.

### 2.8 Pipes: flue and reed

**Flue pipes.** Air from a flue (windway) strikes a sharp lip (labium). Bernoulli-driven flutter sets the air column into oscillation [37][25]. The body is the resonator; the mouth is the generator [25]. Pitch is set by the air column length, not by pipe material [37].

Key voicing parameters:
- **Scale** (diameter-to-length). Wider scale favours fundamental and flute tone; narrower favours string tone [37][17].
- **Cut-up** (mouth height over mouth width). High cut-up reduces higher harmonics; low cut-up increases them [26][27]. Principals typically sit near 1:4 [26]. The thickness of the oscillating jet grows as it climbs from the flue, which sets how many harmonics form [26][81].
- **Wind pressure at the flue.** Pitch rises linearly with pressure over a working range; beyond a critical pressure the pipe overblows, to the octave for an open pipe and the twelfth for a stopped one [25][30]. In one measured pipe the overblow point was above about 100 mm of water [25][30]. Flues go sharp and louder as pressure rises [28]. Lower static pressure reduces the chiff transient [26][30].
- **Nicks** on the languid and lower lip reduce chiff [17]. Heavy nicking gives "a smooth and sluggish attack" [51].
- **Toehole** size regulates wind into the pipe [18][51].
- **Upper-lip bevel**: a sharper bevel generates more harmonics [26].

**Pitch change before cessation.** Pykett measured a pitch variation approaching a semitone (about 6% in frequency) before a flue stops speaking [27]. That is a real input for onsets and releases.

**Reed pipes.** A brass tongue beats against a shallot, and pulses travel up the resonator [37][24]. Pitch is set mainly by the tongue's free length, adjusted by a tuning wire [24][9]. The resonator couples back onto the tongue, influencing pitch and tone [9]. Full-length conical resonators act as an acoustic transformer and give power, like a megaphone [24]. Cylindrical resonators act like stopped flues and suppress even harmonics [24]. Length does not set pitch in a reed as it does in a flue; resonator length mainly sets timbre [77]. Half-length resonators work for pedal reeds because the ear reconstructs a missing fundamental, though only when the harmonic series is extensive [24].

Shallot shape, tongue curvature and wind pressure all shape the harmonic content of the driving waveform [24][51].

The **Vox Humana** has a short resonator; Pykett measured a formant near 1850 Hz in a Wurlitzer example that holds across four octaves [24]. This is a measured target for a model.

**Temperature.** Flues sharpen as they warm: about 31 cents per 10 °C rise in room temperature [8]. Full-length reeds follow flues reasonably well; short-resonator reeds stay nearer their tuned pitch and so sound flat against warm flues [8]. Tongue thermal expansion alone contributes only about 0.17 cents over 10 °C [8]. Tuned bars (Chrysoglott, Glockenspiel) change little and go flat against warm flues [8].

### 2.9 Pipe materials and walls

Metal pipes are usually lead alloyed with tin, plus trace antimony and copper [37]. Modern organ metal runs from about 30% to 90% tin; Baroque pipes were nearly pure lead, with impurities giving strength [55]. Rolled zinc is used for large, cheap low pipes [37]. Copper, brass and others appear rarely [37]. Wooden pipes have softwood bodies and hardwood feet and mouths, and square or rectangular cross-sections [37].

**Alloy and tone: disputed.** Folklore says more lead gives a duller sound and more tin a brighter one [37][54]. Wikipedia says the brighter colour from tin is "optical colour, not timbre" [37]. Lin Yangchen, citing Boner & Newman (1940) and Backus & Hundley (1966), reports that "pipe material has little or no effect" and that tone colour is largely due to geometry and voicing [55]. The Backus & Hundley paper is about wall vibration in flue pipes and its effect on tone [55]. A defensible position: alloy has at most a weak direct effect; wall material and vibration may matter more.

**Walls.** Pykett argues that a wooden swell box lends colour through panel vibrations and re-radiates sound even when closed. Brick or block boxes attenuate all frequencies alike, sounding "without character" [21].

### 2.10 Enclosure: the swell box

A swell box is an enclosure around pipes with movable shutters (shades) [41][18]. A swell (expression) pedal operates the shutters [41][42]. Balanced pedals, which hold any position, are now the norm [21][42].

**Acoustics (Pykett's measurements).** [21]
- Closing the box attenuates high frequencies much more than low ones. It acts as a low-pass filter, "an extreme form of treble-cut EQ" [21].
- A closed wooden box passes the 16′ fundamental (≈30 Hz) almost unattenuated. The averaged response has a corner (3 dB down) near 160 Hz [21].
- Across the closing range, level can change by up to about 35 dB between 30 Hz and 8 kHz [21].
- Sensitivity is greatest near fully closed: the first movement produces the largest high-frequency jump [21].
- A wooden box behaves as a Helmholtz resonator whose tuning changes with shutter aperture [21].
- Wedgwood reported that an 8′ Solo Harmonic Flute at York Minster sounded relatively free of overtones with the box closed, and that opening the shutters brought an upper partial forward [10].

**Shutter mechanics** [21][22][32][33]:
- Unbalanced lever controls dominated British boxes for about two centuries. They self-close [22].
- Balanced pedals with vertical shutters avoid gravitational torque [22].
- Hope-Jones's servo at Birkenhead (c. 1890) was bang-bang, with hysteresis, overshoot and slew-rate limits [22]. His multi-contact pedal drove individual electropneumatic shutter actions, and the same contact principle survives in modern pedals, often with 16 stages [22].
- Willis's "infinite speed and gradation" varied shutter speed, not position, with five closing and six opening speeds [33].
- A mechanical connection has inherent inertia: shutters cannot move arbitrarily fast [34].

GrandOrgue's enclosure model simulates "not just volume change but the accompanying brightness change" [68].

### 2.11 Tremulants

A tremulant "varies the wind supply to the pipes of one or more divisions", making amplitude and pitch fluctuate [38]. Forms:

- **Tremblant fort** (strong): an escape route for wind in the wind trunk [38].
- **Tremblant doux** (gentle): a spring-loaded flap inside the trunk, bouncing as wind passes [38][48].
- **Exhaust tremulant**: lets wind out at regular intervals, defeating the regulator's correction loop [6].
- **Reservoir-shaking**: a weighted motor on the reservoir; the first 20th-century type [38].
- **Fan blades** above the pipes, turned by a motor, forcing unsteady current at the top of the pipes [16].
- **Austin blade**: a blade above the pipes that disturbs the air but does not change wind pressure [38].

Strong tremulants run around 360–400 cycles per minute [50]. Variable tremulants let the organist set speed and depth [38].

**Pipe response.** Flue pitch and loudness follow pressure; higher harmonics can be amplitude-modulated relative to the fundamental at higher depths [28].

**Phase.** On a real organ all pipes on one tremulated wind line beat in phase, because the tremulant defines the phase for them [29]. Sampled tremulated sounds carry a random phase per note, which makes chords "ill-defined and foggy" [29].

**Turbulence.** Pykett's central claim: regular pulsation in the wind becomes "complex and unpredictable frequency and amplitude modulations" through turbulence, and this richness is part of why a good tremulant sounds good [28]. Modelling and additive synthesis can only approximate it, and shallow tremulants are the easy case; faithful deep tremulants need sampled capture [28]. Parametric tremulants (low-frequency modulation of pitch, amplitude and filter) are adjustable and avoid random phase [29].

**Room.** The perceived tremulant depends on the room. Pykett shows that in an anechoic room a frequency-modulated tremulant can vanish, because the ear needs several simultaneous frequencies to detect pitch change [78].

### 2.12 Zimbelstern, bells, traps and accessories

**Zimbelstern (Cymbelstern).** A stop with a star on the case that rotates bells into sound [44]. Known from the 15th century, most common in Baroque organs [47][44]. The older kind has bells with no definite pitch; after about 1700 bells were tuned to specific notes [44]. A wooden or painted star is turned by a windwheel or an electric motor [47]. Some are driven by the same wind as the pipes; Saint Benedict's Zimbelstern is "completely mechanical, utilizing the same wind that makes the pipes sound" [64]. Others are electric with adjustable speed [65]. Praetorius recommended it with the full chorus and with boys' voices [47].

**Glockenspiel / Chrysoglott / tuned bars.** Tuned percussion whose pitch depends on bar dimensions and stiffness, not an air column, and so is temperature-stable [8].

**Traps and birds.** Non-tonal percussion and novelty effects are common on theatre organs; Pykett's simulation of the Rutt organ includes bird whistles and non-tonal percussion [75].

**Chimes and bells** vibrate metal to produce the note, so behave like the bar percussions [8].

### 2.13 Combination action, crescendo and control state

**Combination action.** Stored registrations recalled by pistons [46]. Pistons may be **general** (whole organ) or **divisional** (one division) [46]. Memory levels multiply storage: Casavant's organ at First Baptist Greenville had 12 general pistons; with two memory levels that gave 24, and 32 levels in a 1998 upgrade gave 384 generals [67]. Modern solid-state systems offer up to 128 or 256 memory levels, reversibles and sforzandos [76]. Solid State Organ Systems distinguishes **switching** (reading keys, stops and couplers to decide what speaks) from **capture** (remembering stops) [11].

Sonic relevance: a combination action makes no sound. Registration changes are the central performance gesture, so couplers, enclosures and tremulants must update consistently.

**Crescendo pedal.** The Rollschweller (Walze, Registerschweller) is a wheel on an axle above the pedalboard. Turning it toward the organist adds stops; turning back removes them [45][49]. Viscount describes the Berlin Dom organ's roller taking about four revolutions from ppp to fff, with 104 stages on a dial [66]. A modern crescendo pedal steps through a sequence the builder fixed [45]. A Registerschweller gives no smooth crescendo and removes tone-colour control from the organist [49].

**Expression pedal.** Continuous shutter control; see §2.10 [41][42].

### 2.14 Sonic effects of the action, summarised

- **Tracker**: direct, responsive, velocity-influenced attack [35][36].
- **Electro-pneumatic**: attack set by the chest, largely independent of finger speed [30].
- **Stop action (pitman)**: chest-level delay; not quantified in sources read.

---

## 3. Implications for Schwellwerk

Ranked by sonic impact. "Must" means the instrument will not sound like an organ without it.

### 3.1 Must model

**A. Wind system as a coupled network.**
- Model reservoir pressure as a function of demand: a finite-volume reservoir with a weight or spring law, refilled by a blower. Pykett's 25.4 kg/m² per inch of water is a calibration point [20].
- Model chests and ducts as nodes with volume and conductance, so pallet-open and pallet-close pulses emerge naturally [36]. Fisk's pallet-box-versus-duct rule is directly implementable [36].
- Let chords sag pressure, and model underwinding [16][69].
- Support both a plain reservoir and a fast schwimmer per chest, since they change speech [30][36].
- Model a concussion bellows as a spring-damped element [57] if authenticity matters.
- Keep wind per division or per chest. A global pressure is wrong.

**B. Key-channel topology per note.**
- Each note on each chest has a key channel. Pipes sharing one should couple in attack and blend [35]. Expansion and key chambers are per-note volumes [35].
- Make chest topology configurable: slider, pitman, unit, duplex, universal [1][13][18]. Topology decides which pipes share a channel.
- Treat Phelps's blending claim as a testable hypothesis, not a fact [35].

**C. Pressure-dependent flue speech.**
- Model pitch versus pressure: linear over a working range, sharpening with pressure, with overblow beyond a critical point [25][28].
- Model the speech transient: chiff depends on how close static pressure sits to overblow [26][30]. Make nicks, cut-up and toehole pressure-dependent parameters [17][26].
- Use physical modelling of the jet-and-resonator loop, or a hybrid: sampled steady state plus a transient library indexed by key velocity, crossfaded into the steady state [30]. Pykett's transient-by-velocity method is the practical template [30].
- Model the pitch excursion before cessation, up to about a semitone [27].

**D. Reed speech.**
- Model the tongue as an oscillator with a free-length parameter set by a tuning wire [24].
- Model the resonator as a coupled, impedance-transforming element [9][24].
- Reproduce the short-resonator formant (about 1850 Hz in Pykett's example) and the half-length pedal reed effect [24].
- Reproduce the temperature-response difference between full-length and short-resonator reeds [8].

**E. Swell enclosure.**
- Implement an aperture-dependent low-pass whose corner moves with shutter position (average about 160 Hz in Pykett's data) [21].
- Add a Helmholtz resonance whose tuning moves with the shutters [21].
- Make sensitivity nonlinear: most change occurs near closed [21].
- Model shutter inertia and slew rate, so a fast pedal does not produce instant shutter motion [22][34].
- Expose wood versus masonry character as a parameter [21].

**F. Mixture composition and tuning.**
- Store mixture compositions as interval tables with breaks at any key, not only at octaves [23][39].
- Tune each mixture rank to the natural harmonic series, with the rest of the organ in its chosen temperament [23].
- Expose the resulting beats. Pykett's point is that the beating is part of the sound [23].
- Model scale: quint mixtures should not use pipes narrower than principal scale [23].
- Support tierce and harmonic-seventh ranks as options, with their beats [23].

**G. Couplers and routing.**
- Implement a routing matrix: unison, transposing (octave, suboctave), intra-divisional and forward couplers [60][63].
- Implement Unison Off as an inhibitor [61][62].
- Avoid double-counting notes when couplers chain.
- Keep the visible key movement of mechanical couplers as an optional cue, not sound [85].

**H. Unification and extension.**
- Model unification as many-to-one routing: one rank sounds for several stops, at different pitches [43][15].
- Model extension as sharing pipes across a rank's ends [43].
- Treat derived mutations as their own mode with tempered tuning, because they beat [23].

### 3.2 Should model

**I. Tremulants.** Essential for theatre-organ repertoire; valuable for straight organs.
- Support several types: fort, doux, exhaust, reservoir-shaking, fan and blade [38][6][48][16].
- Model the tremulant as a wind-pressure modulator, not an amplitude LFO, so pitch and amplitude move together as in real pipes [28].
- Keep phase coherent across all pipes on one wind line; do not randomise phase per note as sample duplication does [29].
- Add turbulence-like noise and waveform asymmetry where possible [28].
- Make tremulant character room-aware, since its perceived depth depends on reverberation [78].

**J. Combination action and crescendo.**
- Store registrations with memory levels, generals, divisionals, reversibles and sforzandos [46][67][76].
- Implement a crescendo pedal as an ordered stage sequence that adds and removes stops in the builder's order [45][66].
- Registrations are state. Couplers, enclosures and tremulants must update together.

**K. Percussion and accessories.**
- Zimbelstern: a rotating star of tuned or untuned bells, with speed set by wind or motor [44][47][64][65].
- Tuned bars: bar physics, temperature-stable [8].
- Traps and birds: non-tonal or novelty sounds; sampled is acceptable [75].

**L. Temperature.**
- Model pitch versus temperature: flues sharpen about 31 cents per 10 °C [8]. Reeds respond less, depending on resonator length [8]. Bar percussions respond little [8].
- Support separate temperature per division, since enclosed divisions warm at different rates [8].

**M. Pressure as a user parameter.**
- Expose pressure per division, since voicing is pressure-dependent [26][27][69].
- Model altitude or pressure changes through mouth height, using the Ising/Liljencrants argument that cut-up can restore timbre at different power levels [59].

### 3.3 Could model

**N. Blower and wind noise.** Sampled pipes carry blower noise. Pykett reports that denoising changes the sound "markedly" [24]. Offer both "as recorded" and "denoised" paths, and treat the choice as a sound decision.

**O. Pipe material.** Expose alloy composition as a parameter, noting that its direct tonal effect is disputed [37][54][55]. Wall material and vibration may matter more [21][55].

**P. Room.** Keep samples dry and add room reverberation separately. This is my inference, not a quoted recommendation: since a tremulant's perceived depth depends on the room [78], a room baked into the samples would fix a perception the user cannot change.

---

## 4. Open Questions

1. **Key-to-speech latency** for each action type. I found no sourced measurement. This is the most important missing number for a VPO.
2. **Key-velocity dependence** of attack on mechanical versus electro-pneumatic chests, measured on real instruments.
3. **Pressure pulse magnitudes** on chest open and close for typical tracker and pitman chests. Fisk gives only qualitative examples [36].
4. **Expansion-chamber effects**: Phelps's claims come from one builder's practice [35]. A controlled measurement is needed.
5. **Alloy versus wall vibration**: the Boner & Newman and Backus & Hundley findings are cited secondhand [55]. Read the originals before relying on them.
6. **Swell-box data** across more instruments; Pykett's averaged curves are generic [21].
7. **Tremulant waveforms** across real instruments; the asymmetry Pykett notes needs more data [28].
8. **Reservoir and duct sizing** for resonance. Fisk's duct estimate is unverified [36].
9. **Mixture break rules** as heard, rather than as designed.
10. **Zimbelstern bell tuning** across historical builds.

---

## 5. Glossary (English / German / French)

Terms marked † are background knowledge I did not verify in a source this session.

| English | German | French | Notes |
|---|---|---|---|
| Action | Traktur | Mécanique | Mechanism from keys/stops to chest [18] |
| Key action | Spieltraktur | Mécanique de clavier | Carries key motion [18][4] |
| Stop action | Registertraktur | Mécanique de registres | Carries stop control [4] |
| Balg (bellows) | Balg | Soufflet | Traditional wind supply [20] |
| Blower | Gebläse | Soufflerie† | Rotary fan [18] |
| Boot (reed) | — | Pied† | Lower part of a reed pipe holding shallot and tongue [18] |
| Brustwerk | Brustwerk | Positif de poitrine† | Division at console height [70] |
| Chest | Windlade | Sommier | Windchest [1][18] |
| Choir | Chor | Chœur† | Division behind the player (US usage) [18] |
| Coupler | Koppel | Accouplement | Routing device [18][73] |
| Cornet | Cornett | Cornet | Compound stop, 8/4/2⅔/2/1⅗ [18] |
| Crescendo pedal | Registerschweller / Rollschweller / Walze | Crescendo | Stop-add sequence [45][49] |
| Cut-up | Aufschnitt† | Hauteur de bouche† | Mouth height over width [18][26] |
| Diapason | Prinzipal | Diapason / Montre | Principal chorus pipe [18] |
| Division | Werk | Clavier / Positif | Set of ranks on one keyboard [18][72] |
| Expression pedal | Schwelltritt | Pédale d'expression† | Swell shutter control [41][42] |
| Extension | Extension† | Extension† | Adding pipes to a rank's ends [43] |
| Flue | Kernspalt† | Lumière† | Opening for wind into the mouth [18] |
| Flue pipe | Labialpfeife† | Tuyau à bouche† | Edge-tone pipe [18][25] |
| Foot | Pfeifenfuß† | Pied† | Lower section of pipe [18] |
| Fourniture | Mixtur | Fourniture | Full mixture [23] |
| Great | Hauptwerk | Grand-Orgue | Main division [18][73] |
| Harmonics mixture | — | Fourniture harmonique† | With 7th harmonic [23] |
| Languid | Kernstich† | Languette† | Plate between body and foot [18] |
| Mixture | Mixtur | Fourniture / Plein-jeu | Compound stop [18][39] |
| Montre | Montre | Montre | Façade principal [18] |
| Mutation | Mutation† | Mutation | Sounds a non-octave pitch [18][88] |
| Nicking | Anschnitt† | Entailles† | Cuts on languid and lip [17] |
| Pallet | Ventil | Soupape† | Valve admitting wind [18] |
| Pallet box | Windkasten | Caisse† | Lower part of a pallet chest [18] |
| Pitman | Pitman | Pitman | Stop valve of a pitman chest [13] |
| Positive | Positiv / Rückpositiv | Positif / Positif de dos | Division behind or beside [18][73] |
| Principal | Prinzipal | Montre / Prestant | Open flue of moderate scale [18] |
| Rank | Register / Reihe† | Jeu | One pipe per note [18] |
| Reed | Zungenstimme† | Jeu d'anches† | Beating-reed pipe [18] |
| Reservoir | Magazinbalg† | Réservoir | Pressure regulator [18] |
| Resonator | Resonator† | Tuyau† | Pipe body or reed tube [18][25] |
| Schwimmer | Schwimmer | — | Chest regulator [18] |
| Scale | Mensur† | Échelle† | Diameter-to-length ratio [18] |
| Shallot | Kehle† | Anche† | Tube holding the reed opening [18] |
| Shades | Schwelljalousien† | Jalousies | Swell shutters [18] |
| Slider | Schleife | Coulisse† | Sliding stop board [18] |
| Slider chest | Schleiflade | Sommier à coulisses† | Pallet-and-slider chest [18][89] |
| Sticker | — | — | Pushing rod [18][14] |
| Stop | Register | Jeu | One or more ranks under one control [18] |
| Swell | Schwellwerk | Récit | Enclosed division [18][72] |
| Tracker | Abstrakt† | Abrégé† | Pulling rod [18][14] |
| Tremulant | Tremulant | Tremblant | Wind modulator [38][48] |
| Tremblant fort | Tremulant (stark)† | Tremblant fort | Escape-type tremulant [38] |
| Tremblant doux | Wippfedertremulant | Tremblant doux | Spring-flap tremulant [38][48] |
| Tongue | Zunge | Languette† | Brass reed [18][24] |
| Toehole | Pfeifenfuß† | Pied† | Wind entry to the pipe [18] |
| Unification | Unifikation† | Unification† | One rank, several stops [1][43] |
| Voicing | Intonation | Harmonisation† | Adjusting pipe tone [18] |
| Windchest | Windlade | Sommier | Wind-distribution box [1][18] |
| Zimbelstern | Zimbelstern / Cymbelstern | Cymbale† | Bell star [44][47] |
| Dulcian (reed stop) | Dulcian | Dulciane† | Cylindrical-resonator reed family (in Erfurt listing) [71] |

---

## Sources

1. Craftsman Pipe Organs — "Pipe-Organ Windchests: What They Do and Which Family You Have" — https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/windchests
2. Craftsman Pipe Organs — "Slider Windchests: How the Pallet and Slider Admit Wind" — https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/windchests/slider-windchests-explained
3. Craftsman Pipe Organs — "Electro-Pneumatic Organ Action Explained" — https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/actions/electro-pneumatic-organ-action-explained
4. Craftsman Pipe Organs — "Pipe-Organ Key Actions: Mechanical, Pneumatic, and Electric" — https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/actions
5. Craftsman Pipe Organs — "Inscribed vs Measured Wind Pressure" — https://www.craftsmanpipeorgans.com/documenting-pipe-organs/measurements/inscribed-versus-measured-wind-pressure
6. Craftsman Pipe Organs — "What Does a Tremulant Do?" — https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/wind-system/pipe-organ-tremulant-function
7. Craftsman Pipe Organs — "Pipe-Organ Ciphers: Why a Note Will Not Stop Sounding" — https://www.craftsmanpipeorgans.com/services/repair-emergency/diagnosis/pipe-organ-ciphers-note-will-not-stop
8. Craftsman Pipe Organs — "Temperature Drift in Organ Reeds, Flues and Percussion" — https://www.craftsmanpipeorgans.com/pipe-organ-pitch-and-temperament/reeds-flues-percussion-temperature-drift
9. Craftsman Pipe Organs — "Reed Tongue and Resonator Coupling" — https://www.craftsmanpipeorgans.com/pipe-organ-acoustics/reed-tongue-resonator-coupling
10. Craftsman Pipe Organs — "Pipe Organ Swell Shades and Expression Systems" — https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/expression
11. Craftsman Pipe Organs — "Solid State Organ Systems: Switching and Capture Generations" — https://www.craftsmanpipeorgans.com/console-electrical-control-systems/manufacturers/solid-state-organ-systems-product-generations
12. Craftsman Pipe Organs — "French Carillon Stop: Pipe Mixture or Bells?" — https://www.craftsmanpipeorgans.com/pipe-organ-stops/french-carillon-mixture-stop
13. Organ Historical Society — "Pitman Chests" — https://organhistoricalsociety.org/OrganHistory/works/works15.htm
14. Organ Historical Society — "Windchests and Actions: Pallet and Slider Chests" — https://organhistoricalsociety.org/OrganHistory/works/works10.htm
15. Organ Historical Society — "Windchests and Actions: Unit Actions" — https://organhistoricalsociety.org/OrganHistory/works/works13.htm
16. Organ Historical Society — "Organ Wind" — https://organhistoricalsociety.org/OrganHistory/works/works06.htm
17. Organ Historical Society — "Pipes and Timbres" — https://organhistoricalsociety.org/OrganHistory/works/works03.htm
18. Organ Historical Society — "Organ History Glossary" (James H. Cook) — https://organhistoricalsociety.org/OrganHistory/glossary.htm
20. Pykett, Colin — "The physics of organ blowing" (2020) — http://www.colinpykett.org.uk/physics-of-organ-blowing.htm
21. Pykett, Colin — "Swell boxes and swell pedals – Part 1: Their effect on organ pipe sounds" (2023) — http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm
22. Pykett, Colin — "Swell boxes and swell pedals – Part 2: Mechanisms" (2023) — http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part2.htm
23. Pykett, Colin — "Mixture Stops" (2014) — http://www.colinpykett.org.uk/mixture-stops-on-the-organ.htm
24. Pykett, Colin — "The Tonal Structure of Organ Reed Stops" (2011) — http://www.colinpykett.org.uk/reedpipetones.htm
25. Pykett, Colin — "How the Flue Pipe Speaks" — http://www.colinpykett.org.uk/how_the_flue_pipe_speaks.htm
26. Pykett, Colin — "The physics of voicing organ flue pipes" — http://www.colinpykett.org.uk/physics-of-voicing-organ-flue-pipes.htm
27. Pykett, Colin — "The Physical Modelling of Organ Flue Pipes – a Complete Picture" — http://www.colinpykett.org.uk/complete-physical-modelling.htm
28. Pykett, Colin — "Tremulant Simulation in Digital Organs" (2009, rev. 2016) — http://www.colinpykett.org.uk/digitaltrems.htm
29. Pykett, Colin — "A digital simulation of the St Albans Wurlitzer organ" (tremulant notes) — https://colinpykett.org.uk/simulated-wurlitzer-empire-edmonton-saint-albans.htm
30. Pykett, Colin — "Physical Modelling in Digital Organs" — http://www.colinpykett.org.uk/physmod.htm
31. Pykett, Colin — "Electromechanical Keying Systems – Wiring Diagrams" — http://www.colinpykett.org.uk/electric-action-schematics-electromechanical.htm
32. Pykett, Colin — "Robert Hope-Jones: organ actions 1889–1903" (PDF) — http://www.colinpykett.org.uk/HJ_OrganActions1889-1903.pdf
33. Pykett, Colin — "Willis's 'Infinite Speed and Gradation' Swell Control System" — http://www.colinpykett.org.uk/speedandgradation.htm
34. Pykett, Colin — "Swell Control in Electronic Organs" — http://www.colinpykett.org.uk/swellpedal.htm
35. Phelps, Lawrence I. — "Effects of Wind Chest Design on the Speech of Organ Pipes" — https://lawrencephelps.com/Documents/Articles/effectswindchest.shtml
36. Fisk, Charles Brenton — "The Organ's Breath of Life" (The Diapason, 1969) — https://cbfisk.com/writing/the-organs-breath-of-life
37. Wikipedia — "Organ pipe" — https://en.wikipedia.org/wiki/Organ_pipe
38. Wikipedia — "Tremulant" — https://en.wikipedia.org/wiki/Tremulant
39. Wikipedia — "Mixture (music)" — https://en.wikipedia.org/wiki/Mixture_(music)
40. Wikipedia — "Electro-pneumatic action" — https://en.wikipedia.org/wiki/Electro-pneumatic_action
41. Wikipedia — "Swell box" — https://en.wikipedia.org/wiki/Swell_box
42. Wikipedia — "Expression pedal" — https://en.wikipedia.org/wiki/Expression_pedal
43. Wikipedia — "Organ stop" — https://en.wikipedia.org/wiki/Stop_(organ)
44. Wikipedia — "Zimbelstern" — https://en.wikipedia.org/wiki/Zimbelstern
45. Wikipedia — "Crescendo pedal" — http://en.wikipedia.org/wiki/Crescendo_pedal
46. Wikipedia — "Registration (organ)" — https://en.wikipedia.org/wiki/Registration_(organ)
47. Wikipedia (de) — "Zimbelstern" — https://de.wikipedia.org/wiki/Zimbelstern
48. Wikipedia (de) — "Tremulant" — https://de.wikipedia.org/wiki/Tremulant
49. Wikipedia (de) — "Registerschweller" — https://de.wikipedia.org/wiki/Registerschweller
50. Wikipedia (es) — "Tremulant" — https://es.wikipedia.org/wiki/Tremulant
51. Britannica — "Keyboard instrument: Flue pipes, reed pipes, wind chest" — https://www.britannica.com/art/keyboard-instrument/Flue-pipes
54. Theatre Organ Fact Finder — "Pipe Metal" — https://toff.org.uk/miscellaneous/pipe-metal
55. Yangchen, Lin — "Organ pipe materials microscopy" — https://www.linyangchen.com/Singapore-organ-pipe-microscopy
56. Rister Pipe Organs — "Things You Should Know" — http://www.risterpipeorgans.com/things-you-should-know.html
57. Quadrivium EnsembleBot — "PipeWind – Organ air" — https://ensemblebot.quadrivium.dk/organ-projects/pipewind-organ-blowers
58. The Diapason — "In the Wind . . ." — https://thediapason.com/content/wind-98
59. The Diapason — "The sound of pipe organs at altitude" — https://www.thediapason.com/content/sound-pipe-organs-altitude
60. Inspired Acoustics — "Special features of the MTH organ" — https://inspiredacoustics.com/en/inspirations/blog/special-features-mth-organ/view
61. Garden State Theatre Organ Society — "Manuals and Couplers on a Theatre Pipe Organ" — https://gstos.org/theatre-pipe-organs/manuals-and-couplers-on-a-theatre-pipe-organ
62. American Guild of Organists — "Lesson 3 Coupling Organ Divisions" (video) — https://www.youtube.com/watch?v=0_klGbvYuuk
63. Organteq (Modartt) — "Organteq 2 Tutorial: Couplers" (video) — https://www.youtube.com/watch?v=uXWVoKo1GoY
64. Saint Benedict Parish — "Organ" (Zimbelstern) — https://www.saintbenedictparish.org/organ
65. Cymbelsterns by Ingram — https://www.cymbelsterns.com/cymbelsterns
66. Viscount Organs — "Diary of a Page Turner: Recording at the Berliner Dom" — https://viscountorgans.net/diary-of-a-page-turner-recording-at-the-berliner-dom
67. First Baptist Greenville — Casavant Opus 3583 documentation (PDF) — https://firstbaptistgreenville.com/wp-content/uploads/2026/01/Casavant-Organ-Opus-3583-1984.pdf
68. GrandOrgue — "Enclosure, Swell & Tremulant in GrandOrgue Explained" — https://grandorgue.com/grandorgue-enclosure-swell-tremulant
69. Signal Function Set — "How a Pipe Organ Works: Wind, Pipes, Stops and Divisions" — https://signalfunctionset.com/guides/how-a-pipe-organ-works
70. Royal Society of New South Wales — "The Grand Organ in the Sydney Opera House" (PDF) — https://www.royalsoc.org.au/wp-content/uploads/2024/09/106_12_sharp.pdf
71. Piotr Grabowski — "Erfurt Predigerkirche" (sample set) — https://piotrgrabowski.pl/erfurt-predigerkirche
72. de-academic — "Werk (Orgel)" (from German Wikipedia) — https://de-academic.com/dic.nsf/dewiki/1500390
73. Musikland Sachsen-Anhalt — "Orgelglossar von A–Z" — https://www.musikland-sachsenanhalt.de/beitraege/orgelglossar-von-a-z
74. Le Tourneau Organs — "General Information about Pipe Organs" — https://www.letourneauorgans.com/publication/general-information-about-pipe-organs
75. Pykett, Colin — "A digital simulation of the 1935 Rutt organ at the St Albans organ theatre" — https://colinpykett.org.uk/simulated-rutt-organ-regal-highams-park-saint-albans.htm
76. Z-Tronics — "System 2000 Combination Action" (PDF) — https://static1.squarespace.com/static/59feef0729f1878f055c7521/t/5d67f81dd3c92c0001a8d6b0/1567094815730/Z-Combination+Action.pdf
77. Die Orgelseite — "Sorts of pipes and organ stops" — https://die-orgelseite.de/pfeifenarten_e.htm
78. Pykett, Colin — "The Interaction of Tremulants with Room Acoustics" (2011) — https://www.colinpykett.org.uk/tremsandrooms.htm
81. Logos Foundation — "Aerodynamics of flue organ pipe voicing" (PDF) — https://logosfoundation.org/akoestiek/Aerodynamics%20of%20flue%20organ%20pipe%20voicing.pdf
85. Saint Olaf Church — "Part 40 – Couplers" (video) — https://www.youtube.com/watch?v=tX-tiKTArl8
87. Britannica — "Hauptwerk" — https://www.britannica.com/art/Hauptwerk
88. Sigtermans, Dunster PhD thesis (University of Birmingham eTheses; glossary) — https://etheses.bham.ac.uk/7217/1/Dunster-Sigtermans17PhD_Redacted.pdf
89. Pipe Organ Map — "Build a Slider-Chest Model" — https://pipeorganmap.com/learn/organ-mechanics/slider-chest
90. Nippocast — "Concussion Bellows / Homemade Pipe Organ" (video) — https://www.youtube.com/watch?v=BduA-bvkbrc

*Source-quality note: entries 10, 25–30, 33–34 and 71 were read in full. Entries 2, 4, 9, 12, 14, 16–18, 36, 38–40, 43–46, 49–50, 62–63, 77, 85–90 were read as search-result excerpts or partial pages, so claims that depend on them are stated conservatively. Section numbers in Sources skip 19, 53, 79–84 because those entries were read but are not cited in the text.*
