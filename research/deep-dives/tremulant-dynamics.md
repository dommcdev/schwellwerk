# Theatre-organ tremulants: dynamics, loading, and what “good tremolo” means

**Scope.** A source-focused second pass on the parts of tremulant behavior most likely to be lost in a generic LFO: theatre-organ practice (especially Wurlitzer/Tibia), mechanical and pneumatic dynamics, load feedback, correlated pitch/level/timbre, starts and stops, and the listening room. It audits the claims in [`../09-tremulants.md`](../09-tremulants.md) and the Pykett source audit in [`../36-pykett-articles.md`](../36-pykett-articles.md). This is a research record and a test plan, not a claim that all theatre organs share one ideal tremolo.

## Findings in brief

1. A theatre-organ “tremolo” is not just a faster or deeper classical tremulant. Its musical purpose, pipe voicing, wind pressures, rank-specific assignment, and acceptable pitch excursion can differ. The Tibia Clausa—often a stopped, high-mouth, relatively low-harmonic flue—is a particularly forgiving and expressive recipient of large pressure-driven pitch and level change. This does not license the same setting on strings, reeds, or a full chorus.
2. “Wurlitzer tremulant” is not a single mechanism or fixed specification. Periodical writing describes multiple systems, including bellows/air-dump devices and tremulants that make the regulator move. Organs also have several separate tremulant controls assigned to distinct wind groups. Restoration settings are organ-specific.
3. The best primary technical source found is Dennis Hedberg, “The Physics of Tremolo” (*Theatre Organ*, Nov./Dec. 1987), a deliberately dissenting account. Its opening challenges passed-down lore and presents a concrete Wurlitzer case: a Tibia tremolo sagged under an explicitly enumerated, very heavy coupled registration. It gives mechanism diagrams and argues for analyzing the regulator, tremulant, and load together. It is not a peer-reviewed controlled study, and its particular organ and adjustment are not universal.
4. Pressure is not the same thing as perceived depth. The often-repeated Pykett figures (±30 mm water gauge around 80 mm for one church-flue example; ±100 mm around 250 mm for a theatre-organ example) are examples, not a Wurlitzer standard. Pykett’s pressure trace at the pipe valve (his Fig. 3) and pitch-pressure plot for one stopped pipe (Fig. 4) are more useful than the numbers alone: the waveform can be asymmetric, and pipe response becomes unsafe outside its speaking region.
5. The shared pressure source gives notes a common causal clock, not identical audio envelopes. Pipes have different pressure sensitivities; their wind paths introduce local filtering and lag; turbulent pipe speech produces beat-to-beat irregularity. The “all notes in phase” simplification in the earlier note needs qualification: synchronize the mechanism, but do not assume identical phase, depth, or waveform at every pipe mouth.
6. The air network is a feedback system. Regulator mass, springing, compliance, trunk inertance/resistance, valve law, and the time-varying pipe demand jointly determine pressure. A tremulant may intentionally excite a reservoir/trunk resonance. Conversely, too-stiff regulation can attenuate an exhaust tremulant; a sluggish or overloaded regulator may sag, distort, or lose the desired beat. A wind model that injects an independent pressure sine cannot reproduce these cases.
7. Turn-on and turn-off are observable pneumatic transients, not merely a gain fade. Mechanism deployment, regulator travel, pressure recovery, and continuing note demand should be measured separately. Held notes should not retrigger, but a physically motivated ramp need not be a simple fade of modulation depth.
8. There is no single winner between recorded tremmed pipes and synthesis. Pykett’s case for recordings is strongest for deep, irregular, pipe-specific effects. Its own limitations—uncorrelated captured phases between separate note samples, fixed speed/depth, looping, ambient capture, and possible switching artifacts—are real. A pressure-driven model is controllable and causal but must not claim to reproduce stochastic turbulence exactly.

## Evidence and claim audit

| Prior claim (`09-tremulants.md`) | Audit / refinement |
|---|---|
| Theatre-organ discussions cite ~6.3 Hz for Tibia tremolo (§3.2). | Useful as a reported setting/anchor, not a target. The retrieved primary theatre-organ sources emphasize speed-depth interaction and mechanism adjustment; the 1987 Hedberg article focuses on wind behavior, not a universal rate prescription. Preserve an instrument’s measured rate and state its load/measurement point. |
| ±100 mm wg about 250 mm wg is representative theatre-organ pressure modulation (§3.3). | This is Pykett’s representative example, repeated from his article, not a survey of theatre organs or a Wurlitzer specification. Do not configure it as a default. Hedberg’s article contains actual traces and a Wurlitzer case but the accessible text does not establish that exact excursion as a universal Tibia value. |
| “The tremulant” gives one shared phase (§7.2). | Mechanism motion is shared; pressure propagation through trunks, reservoirs and divided chests can create location-dependent phase and magnitude. Pykett explicitly notes different bass/treble behavior and pipe-to-pipe envelope variation. Use common source state plus local transfer functions, not necessarily one identical per-pipe waveform. |
| A global sinusoidal pressure input can represent a retained-wind or exhaust tremulant. | Only as a deliberately simplified preset. Hedberg, Pykett and Liljencrants describe a coupled regulator/network, with load and resonance effects. Distinguish direct pressure forcing, a periodic vent, a moving regulator, and a fan-at-mouth mechanism. |
| Tremulant starts and stops should be “physically plausible.” | Sound direction, but not yet evidence of a particular time constant. Record switch command, mechanism motion, pressure at multiple nodes, and audio independently. Do not invent a standard attack/release duration. |
| FM/AM/spectral modulation must be correlated. | Correlation is physical, but not necessarily fixed phase or proportional depth. Derive each pipe’s output from local pressure and its response. A register-specific third-harmonic control may be a useful compression, not a universal sufficient model. |
| Use an added stochastic component to imitate turbulence. | This is a hypothesis, not an established transfer model. Pykett argues turbulence is irregular and difficult to model, but does not prescribe a noise spectrum or amplitude. Compare deterministic pressure-only response against recorded cycles before introducing stochastic terms. |

## 1. What theatre-organ sources actually say

### 1.1 A different aesthetic, not simply “more tremulant”

ATOS’s official historical overview says theatre-organ tremulants were “smoother and broader than ever before” and became a defining characteristic, in contrast to occasional solo-stop use in traditional organs ([ATOS, “Innovations”](https://www.atos.org/about/history/theatre-organ-2), “Tremulants” section). This is an institutional historical summary, not a measurement, but it establishes the intended role: tremulation was central to the theatre-organ sound world rather than a rare color effect.

The contrast is not absolute. Classical instruments have forceful devices and theatre organs have mild ones; terms such as *tremblant fort* describe mechanisms/traditions rather than an invariant acoustic depth. The more defensible contrast is functional:

- Historical French practice documents two wind-disturbing systems, the *tremblant doux* / *à vent clos* and *tremblant fort* / *à vent perdu*. Marin Mersenne’s 1635 description is quoted and contextualized by Jonathan Young, “The Tremulant in French Classical Organ Music,” *Vox Humana* (2019), in the section introducing both devices: https://www.voxhumanajournal.com/young2019.html. Young’s article supports a distinction in wind-system action and historical practice, not a quantitative “classical sound” envelope.
- Theatre-organ practice developed pressure, pipework, and rank assignment around expressive effects. ATOS’s history page explicitly connects higher wind pressures to speaking volume and describes the Tibia Clausa as a Hope-Jones innovation/refinement.
- In the theatre-organ literature, an unusually large pitch swing is not automatically a defect on a Tibia. The historical article “Tremulants” in *Theatre Organ* (PDF, 1980s-era article; see source note below) recounts the Hope-Jones shift from keeping pitch nearly constant to allowing voices to go substantially flat, calling the Tibia’s “sobbing” voice the salient example. It also warns that the same exaggerated beat can ruin speech and that other unit-organ stops should be adjusted more mildly. This is trade guidance and aesthetic argument, not controlled comparative psychoacoustics.

This matters because “classical versus theatre” should not be represented as two global presets called shallow and deep. The meaningful variables are pipe/rank, wind pressure, mechanism, registration, and desired musical function. A Tibia-only tremulant may be deep while the Main, strings, Vox, and Tuba have separate, differently adjusted controls.

### 1.2 Rank-specific assignments are documented instrument facts

ATOS instrument records and builder descriptions show multiple independent tabs as actual console architecture:

- The ATOS record for the Virginia Theatre 2/10 Wurlitzer lists **Main, Tibia Clausa, Vox Humana, Tuba Horn, English Horn** tremulants separately. It also records restoration/rebuilding work and distinguishes original Wurlitzer pipework from later additions: https://www.atos.org/organ/illinois/champaign/virginia-theatre (stoplist / “TREMULANTS”).
- Syracuse Wurlitzer Opus 1143 gives **Main, Solo, Vox Humana, Tuba, Tibia** tremulants, and documents wind pressures of **15 inches** for Tibia/Tuba/percussion/relays/swell shades, **6 inches** for Vox Humana, and **10 inches** for the remainder: https://syracusewurlitzer.com/wurlitzer-theatre-pipe-organ (technical specification). This is a useful example that ranks can live at different pressures and receive distinct tremulants. It does not identify pressure excursion or measured frequency.
- ATOS’s Winter Gardens 3/13 Wurlitzer entry lists separate Main, Tuba Harmonic, Tibia Plena, Solo, Tibia Clausa, Tuba Mirabilis, and Vox Humana tremulants: https://www.atos.org/organ/lancashire/blackpool/winter-gardens-opera-house.
- The Virginia Theatre restoration page says care was taken to keep added ranks in Wurlitzer style “through the use of restored pipework, chests, regulators and tremulants”: https://buzardorgans.com/1921-1924-wurlitzer-theater-organ. This is builder/restorer evidence that tremulant and wind components are part of the restoration, rather than post-production effects.

These listings falsify a common oversimplification: one organ-wide oscillator copied to every rank. They do not prove that every listed tremulant has a unique period or that each rank always uses only one device. A rank can be unified across pitches, while duplicated Tibias or sectional wind supplies can have distinct controls.

### 1.3 Tibia: why it can “sob”

The theatre-organ article “Tremulants” (full text indexed by the journal download) explicitly describes Hope-Jones’s high-wind approach and says that the Tibia is the stop that responds well to an exaggerated tremulant beat; the proposed adjustment for other unit stops is only a slight flatward excursion. Pykett’s independent treatment explains a compatible acoustic reason: the Tibia has limited harmonic development, so a large fundamental swing can be musically effective without making a dense high-partial spectrum sound grotesquely unstable (Pykett, “Tremulant Simulation in Digital Organs,” “Frequency variations”; full text: http://www.colinpykett.org.uk/digitaltrems.htm).

The exact generalization should remain narrow. “Tibia” is a family label; construction, scale, mouth, pressure, voicing and octave extension vary. A low-harmonic stopped Tibia is not spectrally invariant under wind change, and its coupled/unified octave pipes may not share a single transfer curve. The article’s phrase “the Tibia is the only stop” is an author’s unit-organ adjustment claim, not a law of acoustics.

### 1.4 Builder and restoration accounts: valuable but not a transfer function

E. S. Pratt, “Effective Tremolos,” *Theatre Organ* (journal PDF linked below), describes practical Wurlitzer-oriented adjustments: deep regulator movement and “sobbing” for Tibia; less exhaust for faster/shallow string and Vox Humanas; and a limit beyond which pressure falls enough to flatten pitch and ruin speech. The article says tremulant rate and depth are coupled to regulator size, weight, and air escape. This is direct builder/technician-style advice, and it contradicts any assumption that controls can always be tuned independently. It is not a measured response surface; treat the prescriptions as account-specific shop practice.

Hedberg’s 1987 article is a strong corrective to treating such advice as unquestionable. He opens by criticizing inherited claims (“if Wurlitzer, Kimball or Morton built it a certain way…”) and asks whether designers and later ATOS custodians understand the physics. He reports seeing a sagging Tibia tremolo at the Orpheum 3/13 Wurlitzer during the 1987 ATOS convention. His “very heavy load” is unusually reproducible as a registration recipe: 16′, 8′, 4′, 2′ Tibia, sub- and super-octave couplers, and an F6–9 chord in second inversion, with the note list supplied in the article. The stated pipe sequence comprises many pipes across the extended rank. Source: Dennis Hedberg, “The Physics of Tremolo,” *Theatre Organ*, Nov./Dec. 1987, opening paragraphs and Fig. 1A/1B; PDF https://journals.shareok.org/theatreorgan/article/download/4206/4185.

The article’s significance is not “all Wurlitzers sag.” It shows that the impressive solo-note Tibia sound can conceal inadequate behavior under the very registration theatre-organ design enables. The all-octaves/couplers recipe increases simultaneous speaking pipe count and demand; the system response has to be tested under that load. It also demonstrates dissent inside the theatre-organ community rather than a uniform restoration consensus.

Restorer/builder accounts and videos are less controlled still. They can reveal valve layout, plumbing, adjustments and the sound before/after work, but an audio demonstration without pressure telemetry cannot establish the pressure waveform or isolate the tremulant from registration, room, microphone, and regulator changes. Record them as case evidence, not calibration data.

## 2. Mechanism and wind-network dynamics

### 2.1 Mechanism taxonomy is causal, not merely historical

The mechanically useful classes are:

1. **Retained-wind / series obstruction or flap.** A moving element perturbs flow in the path without intentionally exhausting the same amount of air. Pykett’s account of the Bédos-style weighted flap says its speed and depth depend on weight, springiness, wind volume and velocity; under sufficiently heavy demand it can blow permanently open and the effect can disappear (Pykett, “Retained-wind tremulants,” Fig. 1). This is load feedback directly at the mechanism.
2. **Air-dump / spilled-wind oscillator.** A valve or pneumatic repeatedly vents wind. Pykett’s Fig. 2 describes a self-oscillating motor/pallet whose rate depends on moving mass, spring, inlet/outlet valve settings; depth depends on these settings and interacts with rate. It is not a commanded sinusoidal pressure source.
3. **Regulator/reservoir motion.** Pneumatic or motor-driven movement perturbs the reservoir lid or Schwimmer. The effective pressure is shaped by regulator geometry and its supply trunk.
4. **Fan above pipe mouths (Austin Universal Air Chest).** OHS’s “Organ Wind” chapter explains that a very large air chest makes rapid chest-pressure fluctuation impractical, so a motor-driven blade disturbs the air above pipes; the effect is a changing pressure difference across the pipe, not simply modulated chest pressure: https://organhistoricalsociety.org/OrganHistory/works/works06.htm (section “Austin Fan Tremulant”). This should be a separate local boundary-condition model.
5. **Pipe-local valve (jazz flute/vibratone).** Pykett describes ranks with a small tremulant valve at each pipe, all operated by a motor; this is a per-pipe interruption/flow condition, not a division-wide pressure oscillator. It is a useful counterexample to “all tremulants share identical wind modulation.”

Historical labels can decorate these types but should not replace them in data. “Tremblant doux” and “fort” often imply retained versus spilled wind, but usage is not perfectly standardized.

### 2.2 Regulator and trunk are part of the oscillator

Johan Liljencrants’s Wurlitzer-focused regulator simulation is unusually explicit about the network. In “Simulation of an Organ Air Pressure Regulator,” he models the supply fan, feeder trunk, regulator input valve, bellows lid mass, bellows compliance, regulated output and load flow using acoustic analogues of resistance, inertance and compliance. The article’s **Fig. 3** is an equivalent network; **Fig. 4** plots a simulated startup, load application, and tremulant-like pulsating load. The stated solver step is 2 ms, and the program computes a 1.5 s trace. These are simulations and model assumptions, not empirical validation; the author explicitly disclaims guaranteed quantitative accuracy.

The article’s central point is directly relevant: tremulant load is an imposed oscillating **flow demand**, while output pressure is a network result. Bellows lid inertia can make output pressure vary during transient loading; the trunk’s inertance can create a pressure transient (“hydraulic hammer” in the article); regulator valve law and stability matter. The page also says a Wurlitzer regulator has a staged three-valve air-control board with progressive opening, which is intended to improve stability. Source: https://fonema.liljencrantz.se/regsim/regsim.html, “A Wurlitzer regulator,” “Analog circuit for simulation,” Figs. 1–4, and “Discussion.”

Liljencrants’s companion “Simulation of an air dump tremulant” is linked there as [1], now at https://fonema.liljencrantz.se/tremsim/tremsim.html (legacy mirror http://www.fonema.se/tremsim/tremsim.html). The simulation page describes the tremulant/regulator as interacting acoustic networks. A separate “Organ Pressure Regulator and Tremulant” describes a novel regulator-driven approach: https://fonema.liljencrantz.se/tremreg/tremreg.html. These are engineer-authored explanatory models, not published measurements from a Wurlitzer factory.

Consequences for a digital model:

- An air-dump tremulant can produce a periodic flow pulse while regulator output pressure is attenuated, phase-shifted, or distorted. The pipe chest does not necessarily see the vent’s waveform directly.
- A moving regulator can be either the intended source of modulation or an unwanted response to load; do not classify every reservoir oscillation as “tremulant.”
- An over-stiff/fast regulator may suppress pressure depth; an underdamped resonance can amplify or ring at a rate set partly by the network.
- Long/narrow trunks and local branches introduce frequency-dependent impedance. Two chests supplied by one source need not receive equal pressure.
- Heavy registration changes mean flow as well as dynamic load. A static pressure-drop model alone misses the modulation-rate feedback.

### 2.3 Hedberg’s sagging Tibia is a load-feedback test, not an anecdote to discard

Hedberg’s explicit chord offers a high-value reproducibility target. It tests coupled extensions and octave couplers at once and is intentionally harsher than an isolated note. A useful experiment should add stepped loading:

1. isolated 8′ note, at bass/mid/treble;
2. 8′ chord;
3. 8′ plus octave couplers;
4. 16′/8′/4′/2′ Tibia with sub/super couplers and the exact Hedberg chord;
5. repeat with other ranks silent, then with representative accompanying ranks.

For every step, log mean flow (or an estimate), chest pressure, tremulant rate/depth, and pipe audio. “The beat sags” can mean at least four different things: rate decreases, pressure excursion shrinks, mean pressure falls, or cycle shape becomes asymmetric. A listener’s word alone cannot distinguish them.

### 2.4 Pressure depth and waveform shape

Pykett reports a maximum peak-to-peak pressure deviation “some 75% about the static value,” giving ±30 mm wg around 80 mm for a church flue example and ±100 mm around 250 mm for a theatre-organ example. In the notation ±A about static P, peak-to-peak is 2A; “75%” in the prose is therefore not a universal engineering convention and should not be copied without declaring the denominator. Use explicit \(p_\mathrm{mean}\), \(p_\mathrm{min}\), \(p_\mathrm{max}\), and \((p_\mathrm{max}-p_\mathrm{min})/p_\mathrm{mean}\).

Pykett’s **Fig. 3** gives three real-time pressure traces measured at a pipe valve: near-sinusoidal (3a), distorted (3b), and asymmetric (3c). He warns that the asymmetric case spends longer at high pressure and can bias perceived pitch sharp. This is a significant correction to the earlier note’s broad statement that a non-sinusoidal waveform is just “style.” The mean pressure and time occupancy matter; equal peak-to-peak excursions need not yield equal mean pitch or sound.

The accessible article does not give a named organ, sample rate, sensor calibration, trace axis values, or uncertainty adequate to turn Fig. 3 into a benchmark. Preserve the figure evidence but do not digitize it as universal data.

## 3. From pressure to correlated pitch, amplitude, and partials

### 3.1 Flue-pipe evidence

Pykett’s **Fig. 4** is a measured frequency-versus-pressure curve for one stopped pipe (the F below middle C, slightly mistuned during the experiment). Over 50–110 mm wg the fitted relation is

\[
f(p)=0.0829p+170.2\ {\rm Hz}.
\]

This is one pipe, one operating interval. The article says lower pressure eventually stops speech and higher pressure becomes unstable; a stopped pipe can jump toward its third partial (twelfth), while an open pipe can jump toward its octave. It is a good example for a local test curve, not a default coefficient for a rank.

Given a measured local curve \(f_i(p)\), compute exact pitch modulation in cents relative to the pipe’s reference pressure:

\[
c_i(t)=1200\log_2\!\left(\frac{f_i(p_i(t))}{f_i(p_{i,\mathrm{ref}})}\right).
\]

This avoids applying a hand-set “cents LFO” independently of pressure. Near the cited linear region, a first-order estimate is

\[
\Delta c_i \approx \frac{1200}{\ln 2}\frac{f_i'(p_0)}{f_i(p_0)}\Delta p.
\]

But the empirical fit should be replaced by a measured curve near speech limits or for a pipe whose response is nonlinear.

For a resampled recording, instantaneous frequency factor is \(r_i(t)=f_i(p_i(t))/f_{i,\mathrm{ref}}\). The source read position must integrate that factor:

\[
\tau_i(t)=\int_0^t r_i(u)\,du,\qquad y_i(t)=x_i(\tau_i(t)).
\]

This gives correct FM without stepping the resampling increment at buffer boundaries. It also changes duration/phase as a real pitch modulation does; preserve phase continuity at tremulant activation rather than restarting the read cursor.

### 3.2 Amplitude and partial balance are not copies of pitch

Pykett says flues generally grow louder and sharper with rising pressure; fundamental amplitude is often approximately linear over a limited region, but upper partials can respond nonlinearly and with different pressure slopes. His **Fig. 5** is an envelope for one pipe of a flute stop on the 2009 Van den Heuvel organ in the Danish Radio concert hall. The modulation nearly suppresses that pipe at minima, while other pipes in the rank are less affected. He attributes part of the difference to divided soundboards and higher treble pressure. This is useful evidence for within-rank heterogeneity, although it is not a theatre-organ Tibia recording.

Model each pipe’s pressure response separately where measured:

\[
A_{i,h}(t)=F_{i,h}(p_i(t)),\quad
f_{i,h}(t)=h\,f_i(p_i(t))
\]

for harmonic index \(h\), with amplitude curves \(F_{i,h}\) not assumed to be scalar multiples. For a compact model, store fundamental gain plus a small set of partial-group controls, but validate against the entire measured harmonic envelope. “Fundamental and third harmonic” (as in the Hauptwerk CODM waveform format) is a format capability, not evidence that two controls suffice for every Tibia or reed.

Pykett’s **Fig. 5** also shows cycle-to-cycle raggedness in the acoustic envelope despite smoother pressure traces. His interpretation is turbulence downstream of the tremulant and at the pipe. It supports treating the *audio output* as more irregular than the mechanical pressure driver. It does not show that a designed random-noise LFO will reproduce the statistics.

### 3.3 Shared cause, local consequences

The ideal causal graph is:

`stop/key demand → branch flow → regulator + trunk + tremulant state → local pipe-foot pressure → pipe-specific response → acoustic radiation → room/listener`

One physical mechanism can synchronize the broad cycle, while local pressure and speech differ. Use a local transfer function \(H_i(z)\), or a small state-space equivalent, between shared source pressure/flow and each windchest/pipe node. The transfer should permit:

- attenuation and phase lag with distance/branch impedance;
- different baseline pressure and regulator feed;
- different pressure-to-frequency and pressure-to-level slope;
- nonlinearity and clipping near speech thresholds;
- optional measured cycle variability in the output response.

Do not add independent phase randomness per note by default: that would destroy a real common source. Equally, do not force every pipe to be identical phase/depth. The phase should emerge from topology/measurement; uncertainty can be represented as an authored local delay only when topology is unknown.

### 3.4 Reeds and other non-Tibia ranks

The strong Tibia effect should not be generalized to reeds. The earlier note correctly warns that beating reeds can respond non-monotonically, and the theatre-organ practitioner source “Tremulants” explicitly counsels a milder setting for most ranks. A reed can change tongue amplitude, striking/contact behavior, pitch, resonator coupling, and harmonic balance together; a pressure-to-cents curve measured on a Tibia is not a reed model. Vox Humana is especially cited in trade writing as a stop for which excessive wobble may become comical or destabilizing.

No located theatre-organ source in this pass supplies a fully instrumented simultaneous pressure/pitch/partial measurement for a Wurlitzer Vox, Tuba, string and Tibia under the same tremulant. This is a major evidence gap; rank-specific conventional settings are not substitutes for the measurement.

## 4. Start, stop, and changing registration

### 4.1 Start/stop involves more than toggling the LFO

The earlier note recommends a smooth start/stop and no note retrigger. Keep the latter. Refine the first: a real stop command can alter valve state, induce a pressure transient, and let a moving flap/regulator ring down. The result may be an attack transient, residual oscillation, or recovery toward regulated pressure. No source inspected here establishes one universal activation duration.

Measure command time \(t_0\), mechanism motion \(q(t)\) if accessible, pressure at regulator/chest/pipe foot, and audio-derived pitch/level. Report:

- onset delay from command to first measurable pressure excursion;
- time to 10%, 50%, and 90% of steady-state modulation depth;
- rate trajectory and overshoot;
- waveform asymmetry and mean-pressure shift during startup;
- residual modulation after release, time to 10% residual;
- dependence on initial note load and on whether the tremulant is enabled before or after notes.

If there is no motion sensor, use pressure/flow as the observable, and clearly label it a proxy. A software implementation can preserve the mechanism state and ramp actuator force/vent conductance; a simple equal-power audio crossfade between “dry” and “tremmed” sample variants is a different behavior and can cause phase cancellation or an audible state jump.

### 4.2 Load changes are part of tremulant behavior

The Hedberg Wurlitzer example and Pykett’s retained-wind discussion both show registration dependence, by different mechanisms. A newly added chord can:

- increase mean flow and lower mean pressure;
- alter the flap/oscillator’s equilibrium and rate;
- damp or excite a regulator resonance;
- change the ratio of low- and high-pressure time;
- push specific pipes toward cessation or mode-jump;
- alter the sound even if the pressure trace at a distant sensor barely changes.

A “tremulant depth vs. number of notes” lookup curve is only a coarse approximation. In a physical wind network, note count is not airflow: pipe scales, wind pressure, stop extension/unification and voicing make the draw nonuniform. If a cheap real-time model cannot solve full pipe flow, use calibrated per-pipe demand coefficients and preserve aggregate flow, rather than note count alone.

## 5. Room modulation: the organ’s effect is heard through a second system

Pykett, “Interaction of Tremulants with Room Acoustics,” reports demonstrations in which room ambience changes subjective tremulant strength and can make some effects seem to vanish; he specifically warns about sampled theatre organs used in a room different from the capture space: https://www.colinpykett.org.uk/tremsandrooms.htm. This claim is qualitative in the inspected text; it supplies no universal dB/RT threshold. It agrees with the broader distinction in `36-pykett-articles.md`: a wet sample already contains the capture room, and added reverb can create double ambience.

The room can obscure or alter cues without undoing the source’s actual modulation. Reflections sum tones arriving at different times; FM changes their instantaneous phase relationship; AM modulates the reverberant tail if it is embedded in the sample or applied after convolution. Therefore specify where modulation enters:

- **Dry-source model:** pressure-derived modulation is applied to pipe sound before shared room propagation. Direct sound and later room energy are consequences of that modulated source.
- **Wet sample:** the captured room tail is already part of \(x(t)\). Resampling the whole sample pitch-shifts and time-warps that ambience; post-gain modulation multiplies it too. Neither necessarily matches the physical source-in-room process.
- **Wet+new room:** risks double ambience and modulation of two different room fields. A/B against unmodulated wet samples before asserting improvement.

Pykett’s separate reported comparison in “Tremulant Simulation in Digital Organs” says ±15 cents at 6 Hz was hard to hear through headphones/anechoic conditions but more apparent through loudspeakers in a room, while 1 dB AM was audible in both. Treat this as an author-reported demonstration, not a universal threshold. It is sufficient to reject headphone-only validation.

Minimum listening matrix: headphones; dry nearfield loudspeakers; loudspeakers with controlled early reflections; longer reverberation; intended installation room. Compare AM-only, FM-only, pressure-derived combined modulation, and recorded tremmed samples at matched level. Include sustained chords and a held note under a changing chord. Randomize samples/listening conditions and include listeners familiar with both classical and theatre-organ styles.

## 6. Algorithm candidates, in order of defensibility

### Candidate A — measured source waveform and per-pipe transfer curves (preferred reference)

For each tremulant/mechanism, acquire a synchronized source trace \(u(t)\) (pressure or flow) and pressure traces \(p_j(t)\) at regulator, chest, and selected pipe feet. Fit the network transfer, then measure \(f_i(t)\), \(A_i(t)\), and partial amplitudes \(A_{i,h}(t)\). Interpolate periodic curves only after phase-aligning cycles to a measured reference.

At runtime:

1. compute mechanism/network state using the current note/stop flow demand;
2. obtain local \(p_i(t)\);
3. map \(p_i\) through measured \(F_{f,i},F_{A,i},F_{h,i}\);
4. use integrated-rate resampling for FM and sample-accurate gain/spectral modulation;
5. retain shared mechanism state during switch transitions and held notes.

This supports causality and can preserve deterministic measured responses. It does not reproduce unmeasured turbulence; add recorded residual only if validation shows a consistent benefit.

### Candidate B — compact calibrated pressure oscillator (practical first engine)

Use a second-order regulator state plus an oscillator/vent state. A transparent linearized core is

\[
M\ddot q + R\dot q + Kq = A\Delta p + F_\mathrm{act}(t),
\]

with pressure-network states for trunk inertance \(L\), resistance \(R_a\), and compliance \(C\), and a nonlinear valve/vent flow:

\[
Q_\mathrm{vent}=C_d\,a(q)\,\operatorname{sgn}(\Delta p)\sqrt{2|\Delta p|/\rho}.
\]

The equation is a proposed reduced model, not a claim that every historical pneumatic behaves as a single oscillator. Fit \(M,R,K,A,C_d,a(q)\) to measured ring-down and steady-state load curves. Bound travel and pressure; prevent negative absolute pressure and nonphysical flow. For an Austin fan, use local mouth pressure/flow boundary modulation rather than this global chest-pressure equation.

### Candidate C — measured tremmed sample pairs, as reference or fallback

Use a captured note variant for deep tremulation where the source is known and the hardware budget allows. Avoid treating each note file as an independent oscillator: align phase to a shared tremulant clock if recordings provide a common phase reference. If no phase metadata exists, do not claim synchronized ensemble modulation. A variant set captures stochastic details but embeds fixed depth/rate and possibly capture-room behavior. Switching held notes needs an explicit policy; retriggering is acoustically risky, while waiting for release can leave notes in the wrong state.

### Candidate D — simple AM/FM LFO (honest approximation)

For a lightweight default, a shared phase \(\phi(t)\) may drive separately shaped AM and FM curves:

\[
g_i(t)=G_i(\phi(t)),\quad
r_i(t)=2^{C_i(\phi(t))/1200}.
\]

Even here, preserve phase continuity, smooth rate changes, and sample-accurate resampling. Label it “synthetic approximation,” not physical wind feedback. Use rank-specific, measured controls when available; avoid converting a UI “depth” directly into a universal cents value.

### Proposed validation metrics

For each pipe/rank/load, report:

- pressure: mean, min/max, peak-to-peak/mean, waveform harmonic distortion, cycle duration, asymmetry, cycle-to-cycle coefficient of variation;
- pitch: cents peak-to-peak, mean pitch bias, waveform and phase relative to pressure;
- loudness: RMS dB cycle curve and minima (including near-silence duration);
- spectrum: \(A_h/A_1\) trajectory for at least first 8 partials where SNR permits;
- coherence: pressure-to-pitch and pressure-to-level magnitude/phase by modulation frequency;
- load response: rate, depth, and mean pressure versus measured aggregate flow;
- event response: onset/release times and hysteresis;
- room response: blinded identification/preference under multiple impulse responses.

## 7. Measurement protocol to close the gaps

### Instrumentation and safety

- Differential pressure transducers at regulator output, windchest, and pipe foot (where a temporary non-invasive tap is acceptable); state range, resolution, calibration, tubing length and sensor bandwidth. Long narrow sensor tubes can distort phase.
- A microphone close enough for high SNR but fixed relative to pipe mouth; optionally a second room microphone to separate source and room behavior.
- Audio sampling at 48 kHz or above; pressure acquisition at a rate sufficient to resolve tremulant waveform harmonics (at least 500 samples/s is a conservative proposed target for a 3–10 Hz fundamental; verify sensor bandwidth).
- Current/position pickup for tremulant actuator and regulator lid if safe; otherwise synchronized video/optical tracking.
- Record stop combinations, couplers, key numbers, pipe identities, nominal pressure, room, temperature, and restoration/configuration state. Never infer historical factory state from a modern adjustment.

### Runs

1. **Baseline:** steady pressure/audio, tremulant off, isolated notes, several dynamics/load states.
2. **Single-note tremulant:** low/middle/high pipes for Tibia, string, Vox, Tuba; at least 20 cycles each; repeat starts.
3. **Load sweep:** increase known ranks/notes in steps; include Hedberg’s exact extended-Tibia recipe where the organ permits it.
4. **Spatial sweep:** same pipe family at several chest positions; bass/treble sections, separate regulators.
5. **Switch events:** activate and release tremulant while notes are already held; repeat with the tremulant on before key-down.
6. **Mechanism intervention:** where a qualified restorer approves, alter one adjustment at a time (vent aperture, spring/weight, actuator travel). Never use an unsafe setting merely to reach a target number.
7. **Room playback:** use dry/close capture and room capture or convolution separately; level-match.

Analysis should retain raw traces. Estimate per-cycle phase by pressure extrema or a Hilbert phase, but inspect the waveform where asymmetric/distorted cycles make sinusoidal phase ambiguous. Fit transfer curves on some pipes and validate on held-out pipes and loads. Report failure cases, not only the preferred setting.

## 8. Source notes (full text, figures, and reliability)

1. **Dennis Hedberg, “The Physics of Tremolo,” *Theatre Organ*, Nov./Dec. 1987.** Full PDF: https://journals.shareok.org/theatreorgan/article/download/4206/4185. Relevant evidence: opening challenge to received wisdom and 1987 ATOS convention observation; opening heavy-load Tibia recipe; Fig. 1A/1B regulator/tremulant geometry; subsequent diagrams and discussion of pressure/load dynamics. The accessible extracted PDF text confirms the chord note list and that a regulator top/mass and springs are diagrammed. Page numbering was not confirmed in the extracted copy; cite figure numbers rather than inventing journal page numbers. Practitioner/technical essay with a concrete observation, not a controlled multi-organ study.
2. **E. S. Pratt, “Effective Tremolos,” *Theatre Organ*.** Full PDF search result: https://journals.shareok.org/theatreorgan/article/download/4021/4000/3954. Full text is visible via journal indexing, including bellows-type drawing, “sobbing” Tibia advice, caution against speech failure and different settings for other ranks. Publication date and printed page range were not independently verified in this pass. Advice should be attributed to Pratt, not universalized.
3. **“Tremulants,” *Theatre Organ*.** Full PDF: https://journals.shareok.org/theatreorgan/article/download/3981/3960. Relevant passage contrasts pitch-constant traditional tremulant with Hope-Jones’s high-pressure/variable-pitch style; identifies Tibia as especially receptive to exaggerated beat; warns about over-exhausting the regulator and destroying speech; names bellows types. The exact author/date/page metadata was not recovered from the download response—verify the PDF title page before bibliographic reuse. This source supplies theatre-organ practitioner discourse, not instrumented transfer data.
4. **Colin Pykett, “Tremulant Simulation in Digital Organs” (written 2009, revised 2016).** Full HTML: http://www.colinpykett.org.uk/digitaltrems.htm. Primary figure evidence: Fig. 1 retained-wind flap; Fig. 2 spilled-wind mechanism; Fig. 3 measured pressure traces; Fig. 4 one stopped pipe’s frequency-pressure curve; Fig. 5 one tremulated pipe amplitude envelope. The article includes methods/interpretations but does not provide full calibration metadata for all figures. It is the source for the 0.0829 coefficient and representative pressure examples. Author’s synthesis argument about turbulence and sampling is a reasoned opinion, not consensus proof that all modeling is futile.
5. **Johan Liljencrants, “Simulation of an Organ Air Pressure Regulator.”** Full HTML: https://fonema.liljencrantz.se/regsim/regsim.html. Wurlitzer-specific regulator photographs/description, equivalent network Fig. 3, simulation traces Fig. 4 and numerical method. Explicit model caveat: assumed parameters/formulas and discrete simulation are approximate; this is not a measured Wurlitzer dataset.
6. **Johan Liljencrants, “Simulation of an air dump tremulant.”** https://fonema.liljencrantz.se/tremsim/tremsim.html. Companion self-oscillating mechanism simulation linked from the regulator article. Builder/engineer modeling evidence, not a universal factory design.
7. **OHS, “Organ Wind.”** https://organhistoricalsociety.org/OrganHistory/works/works06.htm. Educational historical account of regulator-moving tremulants and Austin Universal Air Chest fan tremulant; useful mechanism distinction and figure/photo context, not quantitative pressure data.
8. **ATOS, theatre-organ history and instrument records.** History/innovations: https://www.atos.org/about/history/theatre-organ-2. Virginia Theatre instrument entry: https://www.atos.org/organ/illinois/champaign/virginia-theatre. Institutional and archival evidence for intended role, stop assignment, restoration context; not laboratory measurements.
9. **Buzard Pipe Organ Builders, Virginia Theatre Wurlitzer.** https://buzardorgans.com/1921-1924-wurlitzer-theater-organ. Restoration account; establishes preservation choices and components considered, not quantitative dynamics.
10. **Syracuse Wurlitzer Opus 1143 technical specifications.** https://syracusewurlitzer.com/wurlitzer-theatre-pipe-organ. Instrument-specific wind pressures and tremulant assignment. Public technical description, with no sensor data.
11. **Jonathan Young, “The Tremulant in French Classical Organ Music,” *Vox Humana* (2019).** https://www.voxhumanajournal.com/young2019.html. Historical synthesis and quotation of Mersenne; supports device/practice distinction, not acoustic measurements.
12. **Pykett, “Interaction of Tremulants with Room Acoustics.”** https://www.colinpykett.org.uk/tremsandrooms.htm. Listening demonstrations and perceptual claims; qualitative, not a published threshold study.
13. **GrandOrgue discussion #2332.** https://github.com/GrandOrgue/grandorgue/discussions/2332. Software design discussion (shared LFO, AM/FM, variable-rate resampling), useful implementation dissent/limitations, not historical organ evidence.
14. **Modartt, Organteq physical-modeling explanation.** https://www.modartt.com/organteq_physical_modeling. Vendor description that modeled upstream pressure changes pitch, intensity and spectral content. Feature claim, no disclosed calibration dataset or independent comparison.

### Patent search and negative findings

Searches for Wurlitzer/theatre-organ tremulant patents surfaced many unrelated electronic-organ vibrato/tremolo patents, including US4043243A (“Electronic chorus and tremulant system”) and older electronic vibrato apparatus. These are not evidence of a pipe-organ Wurlitzer wind mechanism. This pass did **not** identify a verified Wurlitzer pipe-organ tremulant patent with relevant claims/drawings. Do not cite the electronic piano or electronic-organ patents as mechanical organ evidence.

The most useful source for Wurlitzer mechanism in this pass is Liljencrants’s photographed regulator and acoustic-network simulation, paired with Hedberg’s journal diagram and load observation. A targeted patent-family search by assignee (Rudolph Wurlitzer Co.), inventor names, CPC/IPC classes for pipe-organ wind chests, and patent drawings remains open.

## Unresolved questions and gaps

- **No verified, calibrated Wurlitzer pressure/audio dataset.** Hedberg reports a real instrument and load-dependent sag; Pykett supplies measured generic organ figures; Liljencrants models Wurlitzer geometry. None is a simultaneous, reproducible, instrumented Wurlitzer Tibia dataset with pressure, pipe pitch, partial amplitudes, flow, and operating conditions.
- **Theatre-organ “typical” rate/depth remain underdetermined.** The 6.3 Hz figure appears in secondary/community discussion, not in a representative instrument survey found here. Need primary builder manuals, restoration worksheets, or measured examples with rank and load identified.
- **Pratt bibliographic metadata and full figure context.** Confirm author/date/page and read the PDF’s title/caption text before quoting adjustment values or treating his design as Wurlitzer-specific.
- **“Tremulants” journal article metadata.** Recover the PDF cover/header, author, date, issue and page numbers. Its text is valuable but should not be cited bibliographically from a bare download URL.
- **Patent coverage.** No relevant pipe-organ Wurlitzer patent located in this search. Search primary patent databases and Hope-Jones/Wurlitzer assignee variants; separate pipe-organ wind devices from electronic instrument tremolo.
- **Restoration evidence.** Seek ATOS chapter newsletters, organ-specific restoration logs, before/after pressure readings, and builder interviews. Current public pages mostly give stoplists and general descriptions.
- **Correlated rank data.** No matched study of Tibia vs Vox vs strings vs Tuba under the same Wurlitzer tremulant and room. This is the largest gap for rank response presets.
- **Room interaction.** Pykett’s listening observations lack a controlled, published protocol and numeric room parameters. Reproduce with dry capture, measured IRs, controlled level, and blinded listeners.
- **Activation transients.** No reliable measured timing curves for switch-on/off were found. Do not hard-code a theatre-organ standard attack/release.
- **Classical comparison is not a controlled comparison.** Historical sources document mechanisms and registration practices, but no matched experiment contrasts a French-classical tremblant doux/fort and a Wurlitzer Tibia on common sensors and listener tests.

## Immediate Schwellwerk experiments

1. Implement an offline analysis notebook for synchronized pressure/audio: detect cycles, estimate local pitch and partial envelopes, and quantify load-dependent rate/depth.
2. If access to a Wurlitzer restoration is possible, request the Hedberg heavy-load chord and an isolated Tibia note, plus pressure at regulator and chest. Document any deviation from the 1987 organ before comparing.
3. Prototype a one-node regulator/trunk model and test whether it predicts measured pressure under held-out load steps. Do not add pipe acoustics until the pressure prediction succeeds.
4. Use one recorded Tibia as the reference for pressure-derived FM/AM, then test a string/Vox as a falsification case for “same curve fits all ranks.”
5. Run held-note switch-on/off trials and room tests. Preserve the raw files and metadata so future model revisions can be checked against the same evidence.
