# 05 – Real organ wind systems and their audible effects

Research note for Schwellwerk. Scope: bellows and reservoirs, wind trunks, chests, concussion devices, "living" versus steady wind, measured pressure dynamics, how pressure changes move pitch, amplitude and timbre, and what existing virtual pipe organs (VPOs) do.

Conventions: 1 mm WC (water column) = 9.80665 Pa [13]. 1 inWC is about 249 Pa [4]. Citations like [n] refer to the Sources list. **[derived]** marks my own calculations from cited numbers. **[unsure]** marks claims I could not fully verify.

---

## 1. Summary

1. **Every traditional organ wind system is a lumped acoustic and mechanical network, not a constant.** It has air-column inertance (trunks), compliance (chests, bellows volume), mass-spring-damper elements (loaded bellows lids, schwimmers), and a feedback regulator (roller or valve driven by the lid). Pressure at the pipe foot is the output of that network driven by the organist's key and stop actions [4][2][6]. Fraunhofer IBP concluded that pressure oscillations and drops are intrinsic to the traditional closed wind system and cannot be eliminated entirely, only reduced by dimensioning [2].
2. **Typical magnitudes.**
   - Working pressures are about 50–120 mm WC, roughly 0.5–1.2 kPa [5]. Baroque examples are about 63 mm (618 Pa) [13].
   - Measured transient fluctuation can reach about 28 % of the static pressure in a typical case and more than 50 % in faulty systems [1]. Carlsson measured a roughly 20 % initial pressure loss at a chest after an 8.6 l/s load step on a 13.5 m trunk [4].
   - A 10 % pressure change is the practical limit for "no robbing" [9].
3. **Characteristic frequencies span roughly 1–20 Hz.**
   - Weighted wedge bellows "grand surge": below 2 Hz [13].
   - Bellows oscillation: 3–10 Hz [2].
   - Weighted reservoir on its air spring: about 7.5–13 Hz at 50–120 mm WC for a 400 mm high reservoir [5].
   - Long wind trunk: 10–20 Hz in practice [2], or about 4 Hz for a 13.5 m trunk [4].
   - Cone-chest register channel: about 11 Hz [3].
4. **Pipe sensitivity is modest in cents but audible.** A flue pipe's pitch is near-linear in foot pressure over its normal range. Two independent datasets give about 0.08–0.09 cents/Pa (≈0.8 cents/mm WC), i.e. about 6 cents for a 10 % pressure change [9][1] **[derived]**. Amplitude rises with pressure, and so do the upper partials. Reeds are less predictable [11].
5. **"Living wind" is a design variable, not a defect.** Builders and researchers (Fisk, Yokota, Bergsten) value controlled instability that the player can influence through touch. They reject "nervous" wind [7][13]. Yokota and Bergsten built the Örgryte and Cornell organs with *switchable* wind systems for precisely this reason [7][22].
6. **Hauptwerk already ships a physical wind model.** Per division it uses a weighted parallel-rise reservoir plus chest, with a damping coefficient, volume and max-load drop parameters. Per-rank depth parameters modulate pitch and amplitude. It does not appear to model trunk wave propagation, concussion bellows, wedge geometry or cross-division coupling [16][15]. Masterpiece (open source) claims to solve "chests, bellows and valves as one system" [19]. Both leave room for a more physically complete and better-validated model.
7. **For Schwellwerk:** implement a small, solver-friendly lumped network (about 10–50 states per organ) at 1–4 kHz control rate. Make it a first-class, user-configurable, preset-driven subsystem (wedge, parallel-rise, schwimmer, blower, historic Cornell-style variants), calibrated against published measurements and with a standard validation test suite (Fisk test, C-minor chord test).

---

## 2. Components and what they do

### 2.1 Feeders, wedge bellows (Keilbalg), and treaders

- Older organs used hand/foot-pumped wedge bellows (hinged, loaded with stones or lead) as both the pump and the store. Up to twelve calcants could be needed on large organs [24]. Örgryte (Gothenburg, Schnitger style) has 12 bellows of 4' × 8' [22].
- **Pressure = lid weight ÷ area** for a parallel lid: Roret example, a 2.0 × 1.5 m table at 8 cm WC needs about 240 kg total load [13]. Liljencrants: P = F/A, e.g. 90 kg on 0.36 m² gives 2.5 kPa [4].
- **Wedge geometry makes pressure depend on opening angle.** Adlung (1768) noted that the higher the hinged board rises, the less its weight presses on the wind, so pipework sounds alternately higher and lower; he recommends large bellows and not opening them too far. Werckmeister claimed a deviation of no more than 1 degree [13] (the passage does not define "degree"). An idealized hinged-lid torque balance gives p ∝ cos θ, or about 3–9 % pressure change at 15–25° **[derived, unsure]**; real fold and linkage forces also matter [4].
- **Inverted-fold (double-rise) reservoirs.** Liljencrants gives the bellows equation F/P = A ± B·0.5·(sin α tan α − cos α), where B is the fold area, α the fold opening angle, plus for inward and minus for outward folds. A single inward-folded reservoir loses pressure as it fills, and a single outward-folded one gains pressure. The classical double (parallel-rise) bellows balances the two with a pantograph [4]. At α = 45° the correction term vanishes [4].
- **Bellows treaders.** Fisk remarked on "the bellows boy whose every bored indiscretion no doubt shook the wind" [13]. Historical treatises demand no audible unsteadiness when feeders begin and end their stroke [13].

### 2.2 Reservoirs and regulators (modern "stable" systems)

- A reservoir stores wind and defines pressure by lid load. A regulator adds an inlet valve operated by the lid, so as pipes consume wind the lid falls and the valve opens further [14][4].
- The classic 19th/20th-century arrangement is blower → regulating valve (roller valve, damper, or curtain) → reservoir → trunk → chest. Mechanical feedback by the lid can easily oscillate, Fraunhofer measured this in several organs [2].
- **Reservoir as mass-spring system.** Taylor (Salford) gives the resonance of a weighted reservoir as
  `f_res = 1882 / sqrt(h · p)`, h in mm, p in mm WC. Example: 400 mm and 75 mm WC gives 10.86 Hz [5].
  The formula has no dependence on lid area. I checked it **[derived]**: with k = γ·P_atm·A/h and m = p·A/g, f = (1/2π)·sqrt(γ·P_atm·g/(h·p)), which gives about 1895/√(h·p). That is close to Taylor's 1882, so the formula is a plain adiabatic air-spring resonance.
  Over 50–120 mm WC and h = 400 mm the resonance falls in about 7.5–13 Hz. The mechanical mass can exceed 100 kg and dominates the dynamics [5]. A centrifugal blower's low-frequency component excited the resonance and produced audible amplitude modulation ("flutter") of the pipes, matching the reservoir top vibration [5][14].
- **Heavy lids versus springs.** Weights add moving mass (slow response, "dip or surge in a sudden chord"). Springs have less mass but force changes with extension [14]. McNeil, on the restored Snetzler at Clare College: a "grand surge" below 2 Hz is most often produced by a weighted wedge bellows, while a "nervous shake" at much higher frequency comes from a sprung, low-mass vertical-rise bellows. Modern organs use small concussion bellows to correct the shake [13].
- **Acoustical mass of a lid:** Ma = Mm/A² (Liljencrants). Table values [4]:

  | Item | Mm (kg) | A (m²) | Ma (kg/m⁴) |
  |---|---|---|---|
  | 5 m × 5 cm trunk (air) | 0.0118 | 0.00196 | 3056 |
  | 5 m × 10 cm trunk (air) | 0.0471 | 0.00785 | 765 |
  | 30 cm small bellows, spring loaded | 1 | 0.09 | 123 |
  | 30 cm small bellows, weighted for 2.5 kPa | 22.5 | 0.09 | 2770 |
  | big weight-loaded reservoir | 400 | 3.6 | 31 |

  Conclusion from [4]: area matters more than mass ("bigger is better"). A heavy small lid makes a useless compensator.

### 2.3 Concussion devices: winkers, schwimmers, Stoßfänger

- **Winker:** small hinged bellows mounted in a trunk wall, pushed by a compass spring. **Schwimmer:** a flat cloth-supported panel in the chest wall or bottom, loaded by springs or weights, working an inlet valve (regulator) [4][14]. Both act as a local air capacitor with near-infinite capacitance if the spring force matches the pressure (for a passive compensator) [4].
- **Stoßfänger** ("shock catchers"): small wedge or parallel-fold bellows on the wind channels to the chests that bridge the time until the large reservoir reacts to increased consumption [25].
- Failure mode: a passive concussion bellows with the wrong spring force sits at an end stop and delivers no volume [4]. Some builders (Goulding & Wood) complain that schwimmers "over-respond" and create "bumps" [13] (no measurements given).
- Audsley warned against fitting a concussion bellows to a trunk connected with a tremulant: the tremulant adds disturbance and the concussion bellows neutralizes it [13].

### 2.4 Wind trunks (Kanäle, Kondukten)

- Treat the air in a trunk as an **acoustic inertance** (mass) at low frequency: Mtube = ρ·L/A [kg/m⁴] [4]. Characteristic impedance Z = ρc/A [4].
- **Worked examples from Liljencrants** [4]:
  - A 5 m × 5 cm trunk has M = 3056 kg/m⁴. A 2.5 kPa step gives dU/dt = 0.818 m³/s², about 12 ms to reach 10 l/s (plus 15 ms propagation).
  - Its Z = ρc/A = 2.1×10⁵ Ns/m⁵. A sudden 10 l/s draw gives a 2100 Pa initial drop; wave reflection can produce an overshoot about 30 ms later. For a 10 l/s step and 100 Pa (4 %) maximum drop, Liljencrants estimates a 23 cm (9 in) trunk.
  - Steady-state viscous loss in the same trunk is small (about 5 mm WC, about 4 % at 10 l/s), which is why a manometer misleads: a slow gauge shows nothing of the fast transients [4].
  - Rule of thumb: a sharp elbow costs the same as 32 diameters of straight tube [4]. Pressure loss ∝ flow², and a treble chord draws only about 4.5 % of the wind of a bass chord [4].
- **Measured example:** Carlsson, church organ, 13.5 m trunk, 15 cm square, 8.6 l/s step: initial transient loss about 20 %, oscillation about 4 Hz [4]. Quarter-wave estimate c/(4L) = 6.3 Hz **[derived]**, but the system's branches, walls and reservoir alter the resonance [4].
- **Chests as Helmholtz-like volumes.** Acoustic capacitance of a closed volume is C = V/(ρc²) = V/(γ·P_atm) [4]. A chest of 0.1 m³ behind the 5 m × 5 cm trunk above gives a trunk-inertance/chest-capacitance resonance of f = 1/(2π√(MC)) of about 3.4 Hz **[derived]**. That is in the same band as measured bellows and trunk oscillations (3–10 Hz [2]).
- **Fraunhofer's practical range:** wedge-bellows oscillation 3–10 Hz; trunk resonances mostly 10–20 Hz in practice. Standard damping methods do not work at these frequencies; open systems (outflow at a valve) damp effectively [2].
- Carlsson (Chalmers, 2002): "the very strong influence of the wind trunk length on the pallet box pressure"; "all tests and simulations point out the dominant role of the wind trunks". Pressures in the tone channel (after the pallet) *can* be influenced by the player through key attack and release; pallet-box pressures cannot [6].

### 2.5 Chests: groove, pallet box, tone channel

- Slider chest: one pallet feeds a whole key channel however many stops are drawn, so the demand on the wind (and attack) varies with registration [13] (Skinner quote, no measurements given).
- Pallet size and robbing (Pykett experiments) [9]:
  - Robbing is the audible pitch deviation of pipes when many stops are drawn.
  - Pallet windway area a1 = d·(l + w) must be about 3× the load aperture for a pressure drop below 10 % (measured for a pallet descent of 6–8 mm, w ≥ 2d). Narrow pallets self-throttle [9].
  - Pressure drop across the pallet versus load aperture is strongly nonlinear. Table (100 mm WC input, d = 6 mm, w = 10 mm): load 125 → 750 mm² gives output 100 → 79 mm WC [9].
  - Bass notes draw far more wind: the generic windway areas in Pykett's model run from about 1570 mm² (bottom C, six stops) to about 150 mm² an octave and a half higher [9].
- Tone channel and groove effects. Angster et al.:
  - In situ measurements on 8 organs in 5 countries found no problematic acoustic resonances in slider-chest tone channels [1].
  - But on a cone chest (Kegellade) a clear "Zitterton" at the start of a note came from an 11 Hz pressure oscillation in the register channel, triggered by the sudden opening of the cone valve. It appeared even with the register off, i.e. it was an acoustic resonance of the register channel [3].
  - Finch & Nolle (1986) studied pressure wave reflections in a note channel [4].
  - Pykett: on key release the pallet closes and the groove stays charged for tens of milliseconds, during which pipes change pitch as the pressure decays [12].
- Tone-channel transients and edge-tone content in the attack are strongly pressure-dependent: mouth-tone frequencies increase with foot pressure (e.g. 1603 → 1608 → 1645 Hz for 553 → 590 → 640 Pa) [28], and mouth-tone modes in a pipe transient track the channel pressure oscillation [27].

---

## 3. Measured wind-system dynamics

### 3.1 Fraunhofer IBP (Stuttgart) CRAFT project

Twelve organ-building firms from nine countries; measurements in Germany, France, Portugal, Spain, Belgium and Hungary; hot-wire anemometer at nine points over the cross-section of the trunk to get flow; C-minor chords as test loads [2].

Findings [1][2][3]:
- Significant pressure drops at higher consumption in every investigated system. Transient oscillations on sudden consumption changes. **Wedge-bellows systems were particularly susceptible** [2].
- Fluctuation relative to stationary pressure: about 28 % in a typical example; more than 50 % in faulty systems [1].
- Simple test for susceptible systems (Mebold [1]): hold a long high note, then play a short three-note chord in the low register. Audible frequency or loudness fluctuation of the high note means pressure oscillations are encouraged [1]. Fisk's version: draw all stops, hold a treble note, repeat a thick bass chord; if the held note stays serene, the wind is "perfect" [13]. Fisk found that scarcely any of the best earlier organs pass [13].
- Remedy: open wind systems with outlet-valve regulation (bellows outlet valve with feedback trunk to the blower; chest outlet valve with spring-loaded piston and rotor). Tested at Falkenhagen and Plainveaux. Oscillation was damped and pressure drop balanced, but the sound was brighter because of higher static pressure, so voicing had to be adapted [2]. A computer design tool for dimensioning closed systems was produced [2].

### 3.2 GOArt (Göteborg) research

- **Carlsson's PhD thesis (Chalmers 2002)**: measurements and numerical simulation of wind systems, full-scale lab rig, and the Örgryte organ with section valves that let different layouts be created. The speed-controlled blower worked very well. "The flexible system in Örgryte offers a certain amount of freedom to tune the wind system to suit the type of music played." Numerical simulation "proved to be most informative and principally correct" [6]. I could not access the full thesis text, only the abstract.
- Örgryte Nya Kyrka organ (Arvidsson, van Eeken, Yokota 2000): 12 bellows of 4' × 8', 3 interchangeable wind systems, 5 Sperrventile (W, RP, OP, BP, Pedal) plus a main shut-off valve [22]. NGORP publication list includes "Wind System Research" (Carlsson), "The Wind Supply System and the Windchests" (Davidsson) and "An Analysis of the Zwolle Bellows" (van Eeken) [23].
- **Cornell Baroque Organ (Yokota/GOArt, 2011–12):** multiple selectable historic wind systems (15th to early 19th century, north and central Germany) via seven valves and 80 feet of conductors. Bergsten placed pressure sensors in Rückpositiv, Hauptwerk, Pedal and bellows plus microphones near the pipes and in the room to create a "fingerprint" of wind-system behaviour [7][8]. Quote: "You want to hear that the organ is breathing, but if it's too much it starts to sound nervous, and can be destructive to the organ sound." [7] Bergsten also observed that Yokota-style pipes are less wind-sensitive than modern ones [7].
- GOArt's *Organ Documentation Manual* specifies documenting bellows, trunks, valves, pressure and dynamic behaviour [40].

### 3.3 Other

- **2026 Acta Acustica paper "From bellows to pipe foot"**: pressure measured at several points in a small flue organ with a robotic key actuator, compared with a "three cavity – three channel" lumped-parameter model characterised by a small set of physically interpretable time constants. It reproduces steady pressures and transient rise times for all pipes. Limitation: pressure assumed homogeneous within cavities [20]. I could only read the abstract and introduction; the paper is probably the most relevant model reference for Schwellwerk and should be read in full.
- **Villegas Curulla & Fabre (CFA 2022):** incorporates the wind-chest reservoir and a foot model into the time-domain pipe simulation (title and reference list seen only) [30].
- **Liljencrants** gives a three-branch decomposition of a complete feeder system: a slow "distant" branch (trunk inertance), a "near" branch (regulator lid compliance, limited by lid acoustic mass), and a "fast" branch (local air compressibility). Required bellows displacement volume Vb ≈ ΔU·Δt, with Δt = Md·ΔU/(Pr − Pc) [4]. A regulator is described by its "droop" (acoustic output impedance). Wedging ribs can produce a *negative* acoustic capacitance, which alone can trigger instability [4].

### 3.4 Historical and aesthetic debates

- Fisk, *The Organ's Breath of Life* (1969), via [13]: "only a certain kind of instability is desirable"; most instability, especially in 20th-century organs, is gross. Variable-pressure wedge-bellows wind is "one of the main features that give genuine old organs their organic character" (Steenbrugge) [13][29].
- Wikipedia (de): Windstößigkeit is the audible effect of unintended pressure variations when playing, up to pitch fluctuation and failure of wind-sensitive pipes (reeds). It occurs mainly on Baroque organs and replicas. Romantic organs demanded absolute stability, so bellows construction was redesigned (feeder + magazine bellows) [24].
- Historical sources want evenness (Adlung, Seidel, Hopkins) while modern writers value flexibility. None of the cited passages measure how steadily old organs actually played [13]. Tůma's Rabštejn study on hand-blown vs electric wind exists but I did not read it [13].
- Bonavia-Hunt "acid test": staccato bass chords under a held treble note often reveal an unstable single-reservoir supply. American practice split treble and bass reservoirs. Pneumatic stop/piston actions can disturb wind by shock waves, so a separate action reservoir is considered essential [13].
- Where flexible wind is used on purpose (Fisk, Yokota), the aim is touch-sensitivity: the player can shape the response through key attack and release [6][7].

---

## 4. How pressure changes affect pipes

### 4.1 Pitch

- **Pykett, stopped diapason tenor E (174.6 Hz):** f = 0.0829·p + 170.2 (f in Hz, p in mm WC), accurately linear between about 174 and 179 Hz; below, the pipe ceased to speak; above, it began to overblow to the twelfth [9]. At 75 mm: 176.4 Hz, so df/dp ≈ 0.047 %/mm ≈ 0.81 cents/mm ≈ 0.083 cents/Pa **[derived]**. A 0.2 Hz criterion (one beat in 5 s against another rank) corresponds to a 2.4 mm change (about 3 % at 75 mm); a 10 % criterion gives about 0.6 Hz (about 6 cents) [9].
- **Angster et al., cornet pipe voiced at 600 Pa:** fundamental rose 6.2 % between 200 and 850 Pa, steep at low pressure; only about 1 % between 550 and 750 Pa [1]. 1 % over 200 Pa is about 17 cents, or 0.087 cents/Pa **[derived]**, in good agreement with Pykett.
- **Pipe-to-pipe differences:** pitch response depends on resonator Q (typically 20–40). Auvray/Fabre/Lagrée report 64 cents per jet-velocity doubling for Q = 20 and 33 cents for Q = 40; a 10 % pressure change implies roughly 2–4 cents **[derived]** [21].
- Reeds are less predictable [11]; reed pipes in general need a particular pressure range (the Craftsman site lists a page on this; not read) [13].
- **Tremulant benchmark:** typical FM depth ±15 cents (0.9 %), AM about 1 dB (12 %) at about 6 Hz. FM was inaudible in an anechoic room (headphones) but a strong wobble with loudspeakers in a room; AM was audible in both [11]. This shows that wind-induced FM is largely perceived through room interaction, which matters for how convincingly a virtual wind effect can be heard in a given reverb/room model.

### 4.2 Amplitude and timbre

- Flue pipes "go sharper and get louder when the pressure rises, and flatter and quieter when it falls" [10]. A third effect: higher harmonics can be modulated relative to the fundamental, mostly with deeper tremulants [10].
- Cornet pipe spectra (Angster): fundamental strongest at low pressure; the octave grows relative to the fundamental with pressure and exceeds it above 650 Pa. Between 550 and 750 Pa the frequency changes by only about 1 % but this spectrum change is what the ear picks up [1].
- Castellengo et al.: at 255, 441, 657 Pa (26, 45, 67 mm WC) the tone "becomes fuller and more intense, the second harmonic increases, and at 657 Pa the pipe is nearly overblowing" [27].
- Edge/mouth tones in the transient scale with jet velocity (about 20.6 → 22.1 m/s for 253 → 292 Pa foot pressure) [28].
- Normal foot pressure range: 500–900 Pa. Over a few tens of Pa to about 10 kPa a pipe passes through several oscillation regimes (underblown, normal, overblown octave/twelfth) [34].
- A conventional dB-per-percent amplitude law for flue pipes was **not** found in the sources I could open. A naive jet-velocity model (amplitude ∝ √p) gives only about 0.4 dB per +10 % **[derived, unsure]**. Quantitative amplitude sensitivity should be fitted from recordings at several wind pressures or from the physical-model literature (Fletcher & Douglas; seen only via search snippet) [unsure].

### 4.3 Attack transient and key/pallet interaction

- A pipe's speech takes about 20–50 periods to reach steady amplitude [26]; that paper's experimental pipes are novel blown-open-tongue pipes, and the authors compare their attack speed to traditional organ pipes. Foot pressure rises during the attack because the pallet opens finitely fast; the transient is also a *load step* on the chest [12][4].
- Pressure waves in the tone channel after the pallet modulate the first tens of milliseconds of the pipe sound [4] (Finch & Nolle figure) [3].
- Fast pallet opening gives a "pluck" and a more explosive start; slow opening softens the attack. Bergsten measured "key touch characteristics" for GOArt [23]. Player control of attack/release shapes tone-channel transients, but the pallet-box pressure is outside the player's control [6].

---

## 5. Existing VPO implementations

### 5.1 Hauptwerk (Milan Digital Audio)

From the Custom Organ Design Module (CODM) manual and the user guides [16][15][17][18]:

- "Fluid dynamics" physical model of air through the wind supply. Flow rates computed separately for each pipe modulate that pipe's pitch, amplitude and harmonic content in real time, so "every pipe interacts with every other pipe". Wind sag, instability and regulator oscillation are modelled [18][15].
- CODM auto-generates, per division, a **weighted parallel-rise reservoir** with chest, regulator valve, controls and indicators. Pressure normally maintained at 6 inWC (about 1.5 kPa) with the pipework causing it to vary. Reservoirs of each division are fed separately from the blower and **do not interact** with each other [16].
- Parameters (per division) [16][17]:
  - `WindModel_TotalResrvrAndWndchstVolMetresCubed`: reservoir + chest volume. A forum user recommends about 1 m³ for most divisions, up to 1.5–2 m³ for pedals with many 16'/32' stops. "If the ranks are well winded but sound static, this number is too high. If they sound a bit flat and are constantly wavering, this number is too low." [17]
  - `WindModel_ResrvrBellowsPositiveDampingCoeff`: damping of the lid. Values 5–10 suggested. Higher is less oscillation per the manual; the forum user claims the opposite effect (contradictory) [16][17].
  - `WindModel_WindchestPressureDropPctAtMaxLoad`: chest drop at maximum load [16].
  - Per rank: `WindSupply_DivisionCodeOfWindchest`, per-note `Amp_...WindModelModDepthAdjustDecibels` and pitch equivalents, projected linearly from the notes 36 and 96 [16].
- Wind draw should represent physical pipes, not microphone perspectives; Hauptwerk forum discussion says three perspectives draw three times as much [17].
- Hauptwerk exposes model update quality and a flow adjustment for systems judged too "wobbly" [15].
- One Inspired Acoustics page says the feature is not available to US customers; the reason is not given, so this should not be assumed to be a patent or licensing issue [39].
- A live "Wind" tab shows modelled pressure and regulator extension [38].

### 5.2 Masterpiece (open source, bonninr)

Feature list: "Wind model: solves chests, bellows and valves as one system; pressure, pitch and level follow the registration" and tremulants with "recorded waveforms; rate and depth drift; per pipe and per chest" [19]. Source and validation not examined.

### 5.3 GrandOrgue

GrandOrgue has tremulants and per-pipe/amplitude controls but, to my knowledge, no physical wind model. **[unsure, not verified in this session]**

### 5.4 Observations on the state of the art

- Hauptwerk's exposed parameters are abstract (volume, damping, maximum-load drop), not builder quantities such as trunk geometry or spring load; I found no published validation against pressure traces **[unsure]**.
- Sample sets contain the wind dynamics of the recorded organ in their attacks (and sometimes loops), so adding a model double-counts unless samples were recorded with steady wind. Open question (see §8).
- Per-division isolated reservoirs miss real cross-coupling through shared trunks, blowers, and shared bellows (e.g. one bellows set feeding several chests, as in Baroque organs) [22][8].

---

## 6. Lumped-parameter model sketch (for implementation)

Time scales, slowest to fastest:

| Level | Element | Time scale / frequency | Source |
|---|---|---|---|
| 1 | Blower + regulating valve (feeder rate, valve) | seconds, plus 3–10 Hz hunting | [2][5] |
| 2 | Reservoir/bellows lid on air spring | 1–13 Hz | [13][5] |
| 3 | Trunk inertance + chest compliance, plus wave propagation | 4–20 Hz; 15 ms one-way for 5 m | [2][4] |
| 4 | Chest, groove, pallet box (schwimmer) | tens of ms | [4][12] |
| 5 | Note channel waves, register channel (cone chest) | tens to hundreds of Hz, 11 Hz in cone chest | [3] |
| 6 | Pipe foot ↔ speech (jet, mouth) | 20–50 periods to speak | [26] |

A minimal ODE network **[derived; my formulation from the cited components]**:

- Reservoir lid: `m·ẍ = (p_r − p_set)·A − b·ẋ − k_fold(α)·x_term`, where p_set = F_load/A with fold terms from Liljencrants' bellows equation [4].
- Reservoir pressure: `dp_r/dt = (γ·P0/V_r)·(Q_in − Q_t − A·ẋ)`; Q_in = Cv(x)·√(max(ΔP_blower, 0)) via the roller/curtain valve.
- Trunk (low-frequency): `M_t·dQ_t/dt = p_r − p_c − R_t·|Q_t|·Q_t`; M_t = ρL/A [4]. For long trunks (13.5 m: about 39 ms one-way), prefer a digital waveguide pair with delay L/c and loss, which reproduces the reflecting surge in Liljencrants' example 5 [4].
- Chest: `C_c·dp_c/dt = Q_t − Σ_i Q_i(p_c) − Q_schwimmer`, with C_c = V_c/(γ·P0) [4].
- Schwimmer / concussion bellows: second-order mass-spring with a valve, Ma = Mm/A² [4].
- Pipe i draw: `Q_i = A_eff,i·√(2·p_foot/ρ)·s_i(t)`, s_i the speech envelope and A_eff = min(flue area, foot-hole area) [9]; at 735 Pa (75 mm) jet speed is about 35 m/s **[derived]**. Pykett fits the windway area of an open diapason 8' as `log10 y = 2.4 − 0.043·n` (mm², n = 1 for CC) [9].
- Pallet / pipe foot loss: ΔP across pallet ∝ Q² and falls to about 90 % at load aperture of about 1/3 of pallet windway [9].

Check numbers **[derived]**: a trunk-chest resonance of about 3.4 Hz for 5 m × 5 cm and 0.1 m³ (stiffness is small, so any integrator with ≥1 kHz rate is fine). The stiffest element is the note channel/groove at hundreds of Hz, which can be treated quasi-statically for pitch control but optionally modelled as a small waveguide for the first-attack surge.

---

## 7. Implications for Schwellwerk

1. **Make wind a first-class subsystem**, separate from the voice engine. It produces, per chest (and tone channel where needed), p_foot(t) at about 1–4 kHz; the sampler uses it to modulate playback rate, gain and spectral tilt per voice.
2. **Expose physically meaningful, builder-recognisable parameters**: lid area, load in kg or mm WC, wedge angle and hinge geometry, fold type (single, double), trunk length, diameter, bends, chest volume, schwimmer present or not (spring, area, mass), blower curve, regulator valve type. Then derive the lumped constants. Ship presets for: wedge bellows with stones (North German Baroque), double-rise reservoir, spring-loaded reservoir, schwimmer-on-chest, blower with open outlet valve, plus Cornell/Örgryte-style configurable systems.
3. **Model wedge bellows explicitly** (pressure varying with lid angle, grand surge below 2 Hz), with optional calcant and stop-action disturbances [13].
4. **Couple divisions through shared trunks and blowers.** Hauptwerk's non-interacting division reservoirs are a limitation [16]. A user-defined network graph (nodes: reservoirs, trunks, chests; edges: valves, trunks) matches how GOArt documented and switched wind systems (Sperrventile) [22][8].
5. **Per-pipe sensitivity:** pitch coefficient default about 0.08 cents/Pa, scaled by rank type and Q (gamba larger, principal smaller) [9][1][21]. Calibrate amplitude and timbre response per rank; reeds need distinct coefficients and pressure windows [13].
6. **Pressure-range safeguards:** outside each pipe's linear region, transition to underblown/non-speaking or overblown behaviour instead of extrapolating pitch [9][24].
7. **Robbing:** model per-note pallet/tone-channel loss (ΔP ∝ Q²), registration-dependent demand and larger bass pallets [9][13]. Key speed can shape the transient [6].
8. **Attack and release:** a short tone-channel model can shape the first partial/edge-tone ramp; on release, retain groove pressure for tens of ms [12][3]. The 11 Hz cone-chest "Zitterton" can be an optional chest type [3].
9. **Tremulants should act on the same pressure state.** All pipes on the wind line beat in phase [Pykett Rutt page; seen in search snippet] [10], so a modulation of the shared wind state is physically correct and avoids the "foggy" random phase of sampled-tremulant approaches. Tremulant interacts with reservoir/concussion settings, so couple it into the network rather than applying an LFO [14].
10. **Validation:** test held treble with bass chords, the C-minor CRAFT sequence and step responses at multiple chests; compare with published traces (Carlsson: 20 % drop and 4 Hz [4]; Angster: 28 % typical fluctuation [1]; Taylor: 7.5–13 Hz reservoir resonance [5]).
11. **User-facing controls:** global flexibility scale, live pressure meters in Pa/mm WC and a short history view [15][38].
12. **Avoid Hauptwerk's perspective-wind artefact:** wind draw should be per physical pipe, not per perspective/microphone rank [17].
13. **Room interaction:** wind FM is strongly affected by room listening conditions [11]; apply wind modulation before reverb.
14. **Performance:** use block-synchronous updates with sub-block interpolation; a waveguide is appropriate for long trunks [15].

---

## 8. Open questions and uncertainties

- **Amplitude and timbre sensitivities:** no sourced dB per pressure percent for common ranks; I need Fletcher and Douglas (1980) or Fraunhofer data (Angster, Miklós) in full and ideally my own measurements.
- **Baked-in wind in samples:** how much recorded wind is already present in attack and loop sections, and how to detect/remove it? Not addressed in the sources found.
- **Full text not accessed:** Acta Acustica 2026 [20], Carlsson thesis [6], Pitsch dissertation [2], Fraunhofer 25-year review [31] and Villegas Curulla & Fabre [30] may give further model parameters and validation data.
- **Wedge bellows quantitative model:** my cos θ estimate is unverified; real wedge bellows have fold, gusset and lever effects. Need measured p versus opening angle from restored organs (e.g. GOArt Zwolle bellows analysis [23]).
- **Reed behaviour:** limited data on reed pitch and amplitude versus wind pressure, and how voicing window varies by rank.
- **Hauptwerk US exclusion:** the cited seller page reports geographic unavailability but gives no reason [39].
- **Perception:** no listening-test data found on how much wind dynamics listeners prefer (Tůma's Rabštejn study on hand-blown vs electric wind is referenced [13] but not read). A Schwellwerk listening protocol would be valuable.
- **Time resolution:** what update rate and interpolation avoid audible stair-stepping in pitch modulation? Hauptwerk exposes this as a setting [15].
- **Per-pipe vs per-chest pressure:** how much pipe-specific foot pressure difference (tone channel, shared with other stops on the same note, own flow) is needed for realism versus one pressure per chest?

---

## 9. Sources

[1] J. Angster, S. Pitsch, N. Zagyva, A. Miklós, "Einfluß von Winddruckänderungen auf den Klang von Orgelpfeifen", Fraunhofer IBP. https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000732.pdf (read in full)
[2] J. Angster, S. Pitsch, A. Miklós, "Design of new wind systems for pipe organs", ISMA 2007. https://publica-rest.fraunhofer.de/server/api/core/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/content (read in full)
[3] J. Angster, S. Pitsch, A. Miklós, "Untersuchung der Ursachen von instabilen Pfeifentönen bei Orgeln", DAGA 2000. https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000074.pdf (search excerpt)
[4] J. Liljencrants, "Pushing and bouncing air: Some reflections on the Theory and Practice of Pipe Organ Wind Supply". https://fonema.liljencrantz.se/airbounc/airbounc.htm (read in full)
[5] A. J. Taylor, "Pipe organ reservoir resonance", Proc. Institute of Acoustics 41(1), 2019. https://www.ioa.org.uk/system/files/proceedings/aj_taylor_pipe_organ_reservoire_resonance.pdf (search excerpts; direct fetch returned 404)
[6] T. Carlsson, "On Dynamic Behaviour of Wind Systems for Pipe Organs", PhD thesis, Chalmers 2002 (abstract). https://research.chalmers.se/en/publication/579
[7] Cornell Center for Historical Keyboards, "Research Questions: Building the Instrument". https://historicalkeyboards.as.cornell.edu/research-questions-building-instrument
[8] Cornell Center for Historical Keyboards, "Wind System". https://historicalkeyboards.as.cornell.edu/wind-system
[9] C. Pykett, "The Calculation of Pallet Sizes". http://www.colinpykett.org.uk/calculating_pallet_size.htm (read in full)
[10] C. Pykett, "Tremulant Simulation in Digital Organs". http://www.colinpykett.org.uk/digitaltrems.htm (search excerpts)
[11] C. Pykett, "The Interaction of Tremulants with Room Acoustics". https://www.colinpykett.org.uk/tremsandrooms.htm (search excerpts)
[12] C. Pykett, "The Physical Modelling of Organ Flue Pipes – a Complete Picture". http://www.colinpykett.org.uk/complete-physical-modelling.htm (search excerpts)
[13] Craftsman Pipe Organs, "Living Wind: Is Variable Pressure Always a Defect in a Historic Organ?" (secondary source summarising Fisk, Adlung, McNeil, Bonavia-Hunt, Steenbrugge, Hopkins). https://www.craftsmanpipeorgans.com/historic-organ-design/historical-wind-raising/living-wind (read in full)
[14] Craftsman Pipe Organs, "Pipe-Organ Reservoirs, Regulators, and Schwimmers Explained". https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/wind-system/reservoirs-regulators-schwimmers-explained (search excerpt)
[15] Hauptwerk Advanced User Guide v9.0.1 (wind supply model tab, model quality preference, flow adjustment). http://downloadhauptwerk.com/documents/hw9/HauptwerAdvancedUserGuide.pdf (URL from search result; direct fetch returned 404, so use with caution)
[16] Hauptwerk Custom Organ Design Module User Guide (WindModel_* and WindSupply_* attributes). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2018/07/HauptwerkCustomOrganDesignModuleUserGuide.pdf (search excerpts); v9 at http://downloadhauptwerk.com/documents/hw9/HauptwerkCustomOrganDesignModuleUserGuide.pdf
[17] Hauptwerk forum, "wind model values". https://forum.hauptwerk.com/viewtopic.php?t=20831
[18] Hauptwerk v6 Advanced Edition features data book. https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf
[19] bonninr/masterpiece (open-source sampler, wind model feature). https://github.com/bonninr/masterpiece
[20] "From bellows to pipe foot: experimental and lumped-parameter analysis of steady-state and transient pressure in a flue organ wind system", Acta Acustica 2026. https://acta-acustica.edpsciences.org/articles/aacus/full_html/2026/01/aacus260078/aacus260078.html (abstract and intro from search only; direct fetch returned 403)
[21] R. Auvray, B. Fabre, P.-Y. Lagrée, "On the Influence of the Q Factor on the Oscillating Frequency of Flue Organ Pipes", Forum Acusticum 2011. http://www.ida.upmc.fr/~lagree/TEXTES/FLUTE/Forum_Acusticum_Auvray11.pdf
[22] University of Gothenburg, "The North German Baroque Organ" (Örgryte). https://www.gu.se/en/music-drama/study-here/music/the-north-german-baroque-organ
[23] Riksbankens Jubileumsfond, GOArt project description with NGORP publication list. https://www.rj.se/bidrag/2002/nationellt-orgel--och-klaverforskningscentrum
[24] Wikipedia (de), "Windwerk". https://de.wikipedia.org/wiki/Windwerk
[25] Walcker-Stiftung, "Orgeltechnik: Winderzeugung". http://www.walcker-stiftung.de/Geblaese.html
[26] P. Rucz, J. Angster, A. Miklós, "Examination of a novel organ pipe construction with blown open tongue", DAGA 2016 (dynamic pipes; attack length and pressure range). http://pub.dega-akustik.de/DAGA_2016/data/articles/000309.pdf
[27] C. Castellengo, "Acoustical analysis of initial transients in flute-like instruments". http://www.lam.jussieu.fr/Membres/Castellengo/publications/1999a1-Flute%20transients%20Analysis.pdf
[28] Y. Sakamoto, J. Angster, S. Yoshikawa, "Relationship between transient sound and mouth tone in flue organ pipes", DAGA 2007. https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/003047.pdf
[29] D. Steenbrugge, P. De Baets, "Aerodynamics of flue organ pipe voicing", 2010. https://blairbatty.ca/tonal/scales/steenbrugge-aerodynamics-2010.pdf
[30] G. Villegas Curulla, B. Fabre, "Incorporating the wind-chest reservoir and a foot model to the organ pipe time domain simulation", CFA 2022. https://hal.science/hal-03848289v1/file/CFA2022_Comm286.pdf (title and references only)
[31] J. Angster, P. Rucz, A. Miklós, "25 years applied pipe organ research at Fraunhofer IBP in Stuttgart", ISMA 2019. http://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf (excerpt only)
[32] H. R. A. Mallock, "Note on the effect of wind pressure on the pitch of organ pipes", Proc. Roy. Soc. A, 1918 (title only; not opened). https://royalsocietypublishing.org/rspa/article-pdf/95/666/99/32516/rspa.1918.0051.pdf
[33] R. Eberlein, "Renaissance der Kegellade?" (summarises Angster's register-channel pressure oscillation findings). http://www.walcker-stiftung.de/Downloads/Blog/Renaissance_der_Kegellade.pdf (search excerpt)
[34] S. Adachi, J. Angster, A. Miklós, "Prediction of overblowing behavior of an organ flue pipe" (foot pressure 500–900 Pa normally). https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/003454.pdf
[36] Cornell Chronicle, "Cornell organ on cutting edge of authentic baroque sound". https://news.cornell.edu/stories/2012/09/baroque-organ-can-replicate-historical-sounds
[37] PipeOrganMap, "Follow the Wind" (Carlsson/Örgryte summary). https://pipeorganmap.com/learn/organ-mechanics/wind-system
[38] Hauptwerk Installation and User Guide (Wind tab indicators). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkInstallationAndUserGuide.pdf
[39] Inspired Acoustics, Pusztaszabolcs sample set page (wind stability control; US restriction note). https://inspiredacoustics.com/en/products/psz
[40] N. Fredriksson, A. Åslund, C. J. Bergsten, *Organ Documentation Manual*, GOArt and Swedish National Heritage Board, 2005. https://gupea.ub.gu.se/server/api/core/bitstreams/75938e57-dd27-4fcd-9379-8fab44292e2c/content
