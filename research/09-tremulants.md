# Tremulants: historical mechanisms, acoustics, measurement, and VPO implementation

## Summary

A pipe-organ tremulant is a periodic perturbation to the wind supply, not simply an audio tremolo effect. Depending on its mechanism and the pipes it serves, it can create correlated amplitude modulation (AM), frequency modulation (FM), spectral/timbral change, and stochastic variation. The modulation is often different from pipe to pipe, while the wind mechanism gives pipes on one division a common timing reference. Retained-wind devices such as the tremblant doux are strongly load-dependent; spilled-wind tremblants, inertial devices, and fans behave differently. Historical terms overlap, so the mechanism and its effect matter more than the label.

For flue pipes, rising pressure generally raises both pitch and sound level; pressure also changes the relative strength of harmonics. A measured stopped flue pipe showed a locally linear frequency-pressure relation of \(f=0.0829p+170.2\) Hz over 50–110 mm water gauge. Pressure excursions reported for gentle church-organ and strong theatre-organ tremulants can be large—approximately ±30 mm wg about 80 mm wg and ±100 mm wg about 250 mm wg, respectively—but those figures are examples, not universal specifications. Reeds respond less uniformly: the beating tongue, shallot, and resonator interact, and pressure changes can alter amplitude, pitch, and timbre in nonlinear, pipe-specific ways. Deep modulation can make some pipes approach the edge of speech or produce unusually strong upper partials.

The rate is commonly several cycles per second: a UK survey reported a typical value near 4 Hz, while theatre-organ discussions cite about 6.3 Hz for tibia tremolo. Neither is a universal target. Perception depends on depth, register, room, and listening position. One cited comparison found ±15 cents of FM at 6 Hz difficult to hear on headphones or in an anechoic environment, but clear through loudspeakers in a room; 1 dB AM was audible in both. Thus an implementation should not equate pitch excursion alone with perceived tremulant strength.

GrandOrgue currently offers a synthesized, AM-only tremulant applied as one scalar per audio buffer to a windchest, and an alternate sampled-wave mode that switches to tremmed/untremmed pipe recordings. Hauptwerk documents a more expressive native model: synchronized rank-specific waveform samples modulate amplitude, pitch, and harmonic content per pipe, and allow starting or stopping while notes remain held. Hauptwerk also supports sample switching. Both strategies have tradeoffs: modelled modulation is adjustable and synchronized but depends on the quality of the measured or authored modulation curves; recorded tremmed samples preserve idiosyncratic pipe behavior but cost memory and can expose phase, switching, and room-ambience discontinuities.

For Schwellwerk, the strongest direction is a hybrid, pressure-driven tremulant system. Model the mechanism and its load dependence in the wind network; use a shared, phase-coherent control trajectory for a division; and map local pressure to per-pipe pitch, gain, and a small number of spectral parameters. Support measured modulation curves and recorded reference variants where available. Provide smooth, sample-accurate starts and stops, and let authors choose whether a particular tremulant is gentle, forceful, or intentionally irregular.

## 1. What tremulants do, and what they are not

The tremulant perturbs the wind feeding one or more divisions or ranks. Its audible result can include a cyclical change in loudness, pitch, and tone colour. These dimensions are related because they arise from a pressure fluctuation, but they are not interchangeable controls. AM changes the envelope; FM changes instantaneous pipe frequency; spectral modulation changes the balance of partials. A generic gain LFO reproduces only the first.

“Schwebung” is also used in organ history and registration, but it has two meanings that should not be conflated. In acoustics, a beat or Schwebung is the envelope fluctuation produced by superposing two close frequencies; its beat rate is the frequency difference. A celeste or undulating rank creates this effect by sounding two independently tuned pipes together. A tremulant instead perturbs the wind and therefore changes the behavior of the pipes themselves. Tremulant-modulated pipes can produce beats when combined with other ranks, but a celeste is not a tremulant. The ordinary acoustic formula for two tones gives a useful comparison, not a model of the wind mechanism. [1][2]

Historically, tremulants could provide a vocal, expressive quality, and their use was codified differently by region and period. French classical sources distinguish the gentle *tremblant doux* from the stronger *tremblant fort*. Eberlein’s survey of historical registration instructions finds that early rules often restricted the tremulant to a few labial (flue) stops—sometimes explicitly excluding reeds and the full plenum—while later practice admitted more combinations. The evidence is prescriptive and contextual, not a claim that a given combination is physically impossible. It does, however, fit the audible risk of a deep tremulant destabilizing a reed or producing an overdone effect across a large chorus. [3][4]

## 2. Mechanisms and load dependence

The traditional French distinction is useful because it describes both construction and behavior:

* **Tremblant doux / retained-wind tremulant.** A flap or movable board acts in the wind conduit without deliberately venting large amounts of air. In a Bédos-style description it gently agitates the wind. Its response depends on the supply system and the air demand of the registration. A lightly loaded division may show a pronounced fluctuation; as more pipes draw wind, the movement can diminish or become irregular. A sufficiently high demand may hold a flap open and effectively suppress its periodic action.
* **Tremblant fort / spilled-wind tremulant.** A valve periodically opens an escape path, causing pressure pulses in the system. Historical accounts describe it as more forceful and more reliable under loud registrations than the doux, though it can create rude fluctuations and mechanical noise. A venting device still interacts with the regulator, reservoir, and trunk; it is not an ideal pressure source.

Other mechanisms include the **Bock** or *Wippfedertremulant*, a weighted or spring-loaded flap that oscillates on the wind trunk; **valve/bellows tremulants**, in which a small bellows and valve generate pulses; and **inertial tremulants**, where a motor with an unbalanced load shakes a reservoir or regulator. The American Institute of Organbuilders taxonomy cited by Craftsman Pipe Organs also identifies exhaust, pressure, inertial, and fan types. An **Austin fan tremulant** moves blades above the pipes on an air chest, disturbing air at the pipe tops rather than simply pulsing the chest pressure. It therefore cannot be represented faithfully as a generic windchest pressure LFO. [5][6][7]

The distinctions are not perfectly standardized across sources or organ-building traditions. “Bock” can refer to a particular mechanism in one account and a broader family in another. “Pressure” and “exhaust” may classify what a mechanism does to the wind rather than its exact construction. In Schwellwerk’s model, these should be explicit mechanism parameters (where wind is injected or vented, its conductance, inertia, compliance, and motion), with historical names as labels or presets—not as the underlying physics.

Load dependence is musically important. A retained-wind tremulant is a component of a coupled pneumatic network: stop selection and notes alter flow, which can change tremulant depth, rate, waveform, and recovery. This can cause the effect to recede or distort as the registration becomes heavier. A spilled-wind mechanism instead introduces a cyclic load, which is filtered by reservoir and trunk dynamics; its response will likewise depend on the wind system, but through a different path. Fan tremulants act locally at pipe mouths and may affect pipe behavior without a corresponding chest-pressure waveform. A VPO that applies a fixed modulation curve regardless of registration misses these differences. [3][5][6]

## 3. Pressure waveform, rate, and depth

### 3.1 Waveform

There is no single canonical tremulant waveform. Descriptions and measurements include near-sinusoidal variation, distorted periodic waves, asymmetric cycles, and irregular or pipe-specific envelopes. A gentle mechanism may produce a rounded pressure oscillation. A valve or reservoir near its travel limits may produce sharper pulses, plateaus, or asymmetric rise and fall. If the pressure spends longer at its high point than its low point, the perceived pitch can be biased sharp; an asymmetric waveform is therefore not merely a change in “style.” [8]

Real pressure fluctuations are not necessarily identical at every pipe. Wind trunks, chest channels, local restrictions, and pipe-foot dynamics filter the modulation. Turbulence and the self-oscillating pipe can add variability, and different pipe positions can experience different pressure. A shared oscillator phase is still a useful model of the mechanism’s common timing, but per-pipe response curves and local wind states should determine the resulting sound. [8][9]

### 3.2 Rate

Rate means cycles per second (Hz), not pitch and not modulation depth. Evidence gives useful anchors rather than a universal range:

* A UK organ/tuner survey reported that most of 31 working tremulants were wind-dumper devices and that the most common rate was about **4 Hz**. The thesis also notes auditory sensitivity to AM around 4 Hz. These are survey findings from a limited sample, not a specification for all organs. [10]
* Theatre-organ discussions identify approximately **6.2–6.5 Hz**, often rounded to **6.3 Hz**, as an acceptable tibia tremolo region. The rate is tied to the particular stop and its musical use. [11][12]
* Hauptwerk’s user guide provides an editable modeled-tremulant rate control but does not state a universal preferred rate in the inspected section. Its CODM supports a tremulant-rate value per modeled tremulant. Rate voicing should thus be described as an authored/voiced property, not a fixed engine constant. [13][14]

The ear’s sensitivity to a modulation depends on its rate and depth, as well as level and context. The Salford thesis excerpts report an example of 10% AM at 4 Hz as typical of a tremulant stop, and cite thresholds that vary substantially with level: roughly 2% AM at 10 Hz and 80 dB versus 7.5% at 40 dB. These figures are contextual psychoacoustic references from the thesis, not measurements of one particular organ’s wind pressure. [10]

### 3.3 Depth and wind pressure

Depth may mean pressure excursion, pitch excursion, gain excursion, or a user-facing subjective setting. Any specification should state which. Pykett reports representative pressure variations of roughly **±30 mm water gauge around 80 mm wg** for fluework and **±100 mm wg around 250 mm wg** for theatre-organ examples, describing each as approximately **75% peak-to-peak relative to the static pressure**. They should be read as illustrative observed/representative values, not safe universal operating limits. Deep fluctuations can approach the pipe’s speaking threshold or destabilize it. [8]

For flue pipes, Pykett gives one measured stopped pipe relation,

\[
f = 0.0829p + 170.2\ \text{Hz}, \quad 50 < p < 110\ \text{mm wg},
\]

showing a local approximately linear increase of pitch with pressure. The slope is pipe-specific. The same source cautions that the pipe may cease speaking if pressure falls too far; its example reports a speaking range of 174–179 Hz, about 2.8% total or ±1.4% around the midpoint. The precise boundary depends on the pipe and its voicing. [8]

Depth in the wind mechanism and depth heard in the room are not the same. Pipe sensitivity, registration, listener position, loudspeaker/room response, and reverberation all intervene. A pressure waveform should therefore be treated as a physical input to pipe response rather than directly labelled “tremulant depth” in cents or dB.

## 4. Effects on flues, reeds, and tone

### 4.1 Flue pipes

As wind pressure rises, flue pipes generally become louder and sharper. Pressure also changes the jet that excites the resonator, so the spectrum can change; at sufficiently large excursions, the pipe may become unstable or stop speaking at the low-pressure part of the cycle. In a flue pipe, higher harmonics can show a larger frequency swing in absolute Hz because they track multiples of the fundamental. A spectral envelope does not necessarily scale as a fixed copy of the fundamental, however: harmonic amplitudes respond nonlinearly to the pressure and voicing. [8][9]

Pykett characterizes the audible tremulant as simultaneous AM and FM. His comparison is particularly relevant for VPO design: a **6 Hz pitch variation of ±15 cents** was difficult to perceive in headphones or an anechoic environment, while the same FM became clear through loudspeakers in a room. By contrast, **1 dB AM**, about a 12% pressure-amplitude ratio in the source’s framing, was audible both in headphones and in the room. The experiment is an author-reported listening comparison rather than a broad controlled threshold study, but it shows that room acoustics can make FM perceptually salient. [9]

The room creates a temporal and spectral reference against which successive pitch positions can be compared. A dry recording or close headphone presentation can suppress that cue, while reverberant loudspeaker playback can reveal it. Sampled wet tremulant recordings carry another problem: their captured room response is modulated with the original sound, while a VPO’s added reverb may not be. Applying a new tremulant to already-wet samples can sound like modulation of the entire recorded ambience rather than of the direct pipe tone. [9]

### 4.2 Reeds

Reed-pipe response is more difficult to reduce to a universal curve. A beating reed couples a metal tongue, shallot, and resonator; pressure can change tongue motion, closure, coupling, pitch, amplitude, and spectral balance. Schwellwerk’s reed-physics research reports that reed pressure response may be irregular and non-monotone, unlike the approximately constant local pitch-pressure sensitivity sometimes measured for flues. At high pressure, tongue impact against the lay can cause a marked pitch rise. Thus a generic flue pressure-to-cents curve should not be imposed on reeds. [15]

Tremulant depth also interacts with reed construction. A Vox humana or a stop with many strong upper harmonics may sound excessively sharp or “ludicrous” under deep modulation, because the harmonics’ absolute excursions increase with harmonic number and their amplitudes may change. A tibia with few strong harmonics, by contrast, may need a large fundamental variation to produce an equally vivid effect. Historical registration advice to use tremulants selectively with reeds and full choruses has a plausible acoustical basis, even though practice varies. [3][4][8]

Some pipes nearly stop speaking near the pressure minimum. This produces ragged envelopes and cycle-to-cycle irregularity rather than smooth textbook AM. Divided chests can show different pressure changes in bass and treble; pipe location and local wind paths matter. Turbulence and instabilities produce stochastic variation. Captured samples preserve these effects, but a deterministic synthetic model should not imply that a single sinusoid captures them. A measured waveform plus a small, bounded, pipe-specific irregular component is a plausible compromise; the amount and spectrum of that component remain an empirical question. [8][9]

### 4.3 Tremulant versus tremolo, vibrato, and celeste

“Tremolo” in musical speech often means loudness modulation, while “vibrato” usually means pitch modulation; pipe-organ tremulants can generate both from wind variation. A rotating Leslie adds Doppler motion and spatial modulation, which is not equivalent to a wind-driven tremulant. A celeste produces beating between separate ranks. Schwellwerk should expose the actual physical dimensions—pressure, pitch, gain, spectrum, and spatial response—rather than forcing all these phenomena into one ambiguously named depth parameter. [1][2][9]

## 5. Start, stop, and registration behavior

A tremulant’s start and stop are dynamic events. The mechanism accelerates or settles, a reservoir or bellows moves, and the pipe’s acoustic state responds. Starting the effect should not require re-triggering every held note. In a valve-based mechanism, pressure may rise or fall over multiple cycles rather than appearing instantly at full depth. A held note should retain phase continuity, while its modulation depth and perhaps rate approach the active state smoothly.

Theatre-organ builder accounts emphasize that tremolo speed and depth are mechanically related: regulator travel, inlet and outlet adjustment, and the amount of air exhausted can affect both. Pratt’s description of Wurlitzer practice says tibia tremolo may require deep regulator collapse/rebound (“sobbing”), while strings and Vox Humanas are set to exhaust less air more quickly for a shallower, faster effect. This is organ-builder guidance rather than a general measured transfer function, but it underscores why independent “rate” and “depth” sliders do not always correspond to independent physical variables. [12]

Registration changes should influence pressure when the tremulant mechanism is load-sensitive. The system may also have hysteresis: the transient after adding stops can differ from the transient after removing them. A physics-driven model can represent this with reservoir compliance, inertia, and valve conductance; a purely audio-rate LFO cannot. For sampled modulation, a load-aware controller can adjust depth or waveform based on the modeled wind state, while the measured per-pipe curve provides the sound response.

## 6. Virtual pipe organ approaches

### 6.1 GrandOrgue: synthesized AM and recorded variants

GrandOrgue’s documented ODF tremulant types are `Synth` (default) and `Wave`. For `Synth`, `Period` specifies the period in milliseconds, and the documented range is **32–441000 ms**; `StartRate` and `StopRate` are each **1–100**, and `AmpModDepth` is **1–100**. The code turns the synthesized tremulant into a mono 44.1 kHz sine-wave sample with attack, loop, and release sections. Start and stop rates determine the duration of those transitions; the synthesized sample is then processed through the normal sampler machinery. [16][17]

In the engine path inspected, a tremulant task renders the synthetic signal and retains its last sample as a volume value. The windchest task multiplies that scalar with the windchest volume and attached tremulant volumes. Thus the synthetic modulation is **AM-only and effectively one scalar per audio buffer for the attached windchest**; it does not directly modulate pipe pitch or spectrum and does not make modulation depth depend on individual pipe response or wind load. The precise temporal granularity is tied to the engine’s audio-buffer period. [18]

GrandOrgue’s `Wave` method is different: pipe providers can select tremmed or untremmed recorded variants where the ODF marks them available. The engine switches sample state and aligns/crossfades sample sections. This can preserve pipe-specific recorded AM, FM, and timbral behavior, but it inherits the general limitations of alternate recordings: sample memory, variant availability, switching behavior, and differences in phase and ambience. A single “wave tremulant” name should not be mistaken for a generic modulation waveform applied to a sample. [16][19]

The GrandOrgue community discussion for issue #709/discussion #2332 documents plans and design discussion for adding pitch modulation, phase/depth controls, and a Hauptwerk-compatible LFO-wave mode. The proposed approach discusses variable-rate resampling and a shared modulation cursor for AM and PM, and rejects coarse per-buffer sampler-increment changes because they can create a staircase. This is evidence of a development discussion, not proof that all described features are released in a particular build. For Schwellwerk, the point is architectural: audio-rate or smoothly interpolated modulation is needed for pitch, and phase alignment between modulation dimensions matters. [20]

### 6.2 Hauptwerk: native model and alternate samples

Hauptwerk’s v9 Custom Organ Design Module guide states that native tremulant waveform samples define the LFO shapes used to modulate **amplitude, pitch, and harmonic content separately in real time**. The modulation is synchronized across all pipes attached to a tremulant, and can start and stop realistically while notes are sounding. The waveform set is specified per rank because different ranks respond differently, while one tremulant object provides the shared rate and control. The CODM guide’s native format includes a pitch-and-fundamental-amplitude waveform and a separate third-harmonic-amplitude waveform. It specifies sample naming, pitch metadata, and a minimum 10 ms pre-loop region and loop. [13][14]

This is not simply an arbitrary sine LFO copied to every pipe. The documentation’s per-rank waveform sets allow the modulation response to vary with pipe pitch and rank, while the tremulant’s timing remains synchronized. A Hauptwerk user guide confirms rate voicing for modeled tremulants and allows the user to adjust rate while playing. This supports independent rate voicing and synchronized phase behavior, though the manuals do not disclose the full DSP implementation. [13][14]

Hauptwerk also supports real tremmed and untremmed sample pairs. Its CODM guide describes alternate ranks switched by a virtual control; held notes may optionally retrigger on the switch. This retains the original pipe’s recorded tremulant behavior but presents a different compromise: retriggering causes an attack discontinuity, while not retriggering can leave a held sample in the wrong tremulant state until note release or a later switching point. [14]

A third method, tremulant through Hauptwerk’s wind model, is described in Andrea Bonzi’s comparison of approaches. Bonzi reports that the method can create plausible per-pipe FM and AM and allow user adjustment through air proportions, but says it is rarely used and that Hauptwerk advises against it. This is a single developer’s report and test, not a vendor guarantee; it is nevertheless useful evidence that a wind-model tremulant can produce richer pressure-linked behavior than a detached LFO. [21]

### 6.3 Comparison

| Method | Strengths | Main costs and risks |
|---|---|---|
| Fixed synthetic AM | Compact, adjustable, easy to author; predictable | No intrinsic pitch or timbre change; often independent of wind load and pipe identity |
| Alternate tremmed recordings | Captures real pipe-specific irregularity and spectral change | More recordings/RAM; phase and ambience mismatch; switching/retrigger compromises; rate/depth often fixed |
| Per-pipe modulation waveforms | Synchronized, adjustable timing; can represent AM, FM and selected harmonic changes; held notes need not retrigger | Requires measured/authored curves; format and editing complexity; limited dimensions may miss stochastic flow and nonlinear interactions |
| Pressure-driven wind/mechanism model | Links load, mechanism, and per-pipe response; can produce causal starts/stops and registration dependence | Needs organ/network parameters and calibrated pipe transfer curves; model errors can be audible; computational complexity |
| Hybrid model + sample references | Can retain measured individuality while preserving adjustable/load-aware behavior | Most authoring and validation effort; must manage wet samples, phase, and parameter identifiability |

## 7. Implications for Schwellwerk

### 7.1 Represent the physical cause and the acoustic result separately

Treat a tremulant mechanism as a component attached to a defined point in the wind network. For a retained-wind device, model its obstruction/motion, compliance, and interaction with flow. For an exhaust device, model the vent conductance and timing. A fan-type effect needs a local pipe-mouth or chest-top disturbance rather than an invented global pressure pulse. The historical labels can choose reasonable presets, but the underlying parameters should remain inspectable.

The mechanism should output local pressure trajectories \(p_i(t)\) (or a pressure perturbation plus baseline), not a finished gain curve. Each sounding pipe then maps its local pressure to pitch, gain, and spectral response. A general form is

\[
\Delta c_i(t)=F_{c,i}(p_i(t)),\qquad
g_i(t)=F_{g,i}(p_i(t)),\qquad
\mathbf{s}_i(t)=F_{s,i}(p_i(t)),
\]

where \(\Delta c_i\) is cents, \(g_i\) is gain, and \(\mathbf{s}_i\) is a small vector of spectral controls. For a measured pipe, fit these mappings from pressure and audio recordings; otherwise use a rank/pipe-class estimate with conservative limits. Keep reed and flue defaults distinct, and do not assume pressure sensitivity is a linear universal constant.

### 7.2 Synchronize the mechanism, not identical pipe responses

Use one phase-continuous mechanism state per physical tremulant (or connected wind system), shared across attached ranks. Allow local phase delay or filtering when supported by measurements or network topology, but avoid unrelated per-pipe oscillators by default: independent phases destroy the coherent behavior of pipes exposed to one mechanism. At the same time, do not force identical amplitude and waveform on every pipe. The same pressure can produce different pitch, loudness, and spectral responses in a bass flue, a tibia, and a beating reed.

For sampled pipes, apply FM with a high-quality variable-rate resampler or a phase-vocoder/other method where duration preservation is needed. For small excursions, resampling shifts partials coherently and is a reasonable starting point. Modulation should be smooth at sample rate or with a sufficiently high-rate interpolated control signal; changing read increment only once per large audio buffer risks audible stepping. AM, FM, and spectral changes should share a timing reference, with explicit phase offsets available for measured cases.

### 7.3 Make load dependence opt-in, measurable, and stable

A pressure-driven retained-wind tremulant should react to the same notes and stops that load its supply network. This naturally captures weakening, distortion, and recovery under heavy demand. Offer simpler preset mechanisms for ordinary organs, but do not claim physically load-dependent behavior unless wind flow is actually coupled to the tremulant state. For real-time stability, constrain valve travel and pressure, use bounded parameter ranges, and validate the solver under simultaneous key/stop changes.

Provide instrumentation for authors: display mechanism travel, source pressure, local windchest pressure, and a representative pipe’s mapped cents/gain. Record these alongside reference audio. A trace-based calibration workflow can fit rate, depth, phase, pressure-to-pitch, and gain curves from a real organ. Distinguish measured values from inferred defaults in organ data.

### 7.4 Start and stop without note retrigger

On activation, ramp mechanism motion or modulation depth with a physically plausible attack; on deactivation, allow the mechanism to coast or settle instead of abruptly zeroing the effect. Preserve oscillator phase across the transition so held notes do not jump. Mechanism types should be allowed different start/stop curves. A very fast switch can still be offered as an explicit artistic option, but it should not be the only behavior.

### 7.5 Handle room and sample ambience deliberately

Keep modulation on the dry pipe source before shared room convolution where possible. If the source sample is already wet, expose that fact and avoid blindly adding strong modulation to its captured reverberation. Compare tremulant voicing over headphones, dry monitors, and the intended reverberant output: FM may be understated in dry listening and more evident in a room. A/B controls should let a developer compare measured pipe variants, the current model, and the room response without changing unrelated parameters.

### 7.6 Authoring features worth prioritizing

1. Mechanism type and attachment point; division/rank assignment.
2. Rate, depth, waveform or physical travel/vent parameters, and separate smooth start/stop behavior.
3. Shared phase plus optional measured per-rank/per-pipe response curves and local delays.
4. Pressure-to-cents, pressure-to-gain, and low-order spectral-response data; separate flue/reed defaults.
5. Optional measured modulation waveforms or tremmed/untremmed sample references, with explicit switching and ambience policy.
6. A load-sensitivity setting or wind-network coupling, clearly distinguishing physical simulation from a fixed effect.
7. Diagnostics/visualization for wind pressure, modulation phase, pitch excursion, and gain.

## 8. Open questions and recommended measurements

The sources establish important mechanisms and plausible scales, but do not provide a universal quantitative transfer function. Schwellwerk should prioritize its own measurements:

* Record pressure at the regulator, chest, and (where feasible) pipe foot while capturing close-mic audio of representative flues and reeds. Include the tremulant alone, several registration loads, and held notes at multiple pitches.
* Estimate rate and waveform at each pressure node; report peak, peak-to-peak, mean shift, harmonic distortion, and cycle-to-cycle variation rather than only “depth.”
* Track fundamental frequency in cents, RMS level in dB, and harmonic amplitudes through each cycle. Compare bass/treble and pipes at different chest locations.
* Measure activation and deactivation transients, including time to steady depth and residual oscillation after switch-off. Repeat with different registrations to reveal load dependence and hysteresis.
* Compare dry and reverberant playback at several listening positions. A perceptual test should vary AM and FM independently and jointly; Pykett’s room comparison suggests that headphones alone are insufficient.
* For reeds, include different constructions (Trumpet/Posaune, Oboe, Vox humana, Clarinet/Krummhorn) and monitor speech stability. Do not extrapolate one reed’s response to an entire family.
* Evaluate whether a small number of spectral controls (for example fundamental and third-harmonic amplitude) is enough for the target instrument, or whether captured modulation waveforms are needed.

Important unresolved points include how frequently real organs provide synchronized pitch and amplitude curves in accessible sample sets; how much phase lag occurs between windchest and pipe foot; whether theatre-organ tibia pressure depths are representative beyond the cited builder accounts; and how best to preserve the ambience of wet recordings when modulation is applied. Public Hauptwerk documentation establishes the waveform-based feature set but not its full internal DSP or the exact physical interpretation of each curve. Those limits should remain visible in technical comparisons.

## Sources

1. “Schwebung” — German Wikipedia. https://de.wikipedia.org/wiki/Schwebung
2. “Tremulant” — Wikipedia. https://en.wikipedia.org/wiki/Tremulant
3. “Verwendung des Tremulanten” — Eberlein, Walcker-Stiftung (PDF). http://www.walcker-stiftung.de/Downloads/Blog/Verwendung_des_Tremulanten.pdf
4. “The Tremulant in French Classical Organ Music” — Jonathan Young, *Vox Humana Journal* (2019). https://www.voxhumanajournal.com/young2019.html
5. “Pipe Organ Tremulant Function” — Craftsman Pipe Organs. https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/wind-system/pipe-organ-tremulant-function/
6. “Austin Fan Tremulants” — Craftsman Pipe Organs. https://www.craftsmanpipeorgans.com/organ-builders/austin/austin-fan-tremulants/
7. “The tremblant doux and the tremblant fort” — The Couperin Heritage. https://couperin-heritage.org/en/instrument/stops/tremulants
8. “Tremulant Simulation in Digital Organs” — Colin Pykett. https://colinpykett.org.uk/digitaltrems.htm
9. “Interaction of Tremulants with Room Acoustics” — Colin Pykett. https://colinpykett.org.uk/tremsandrooms.htm
10. “The effect of wind pressure fluctuations on the sound of the pipe organ” — Alan J. Taylor, University of Salford thesis (search-result excerpts and repository record). https://usir.salford.ac.uk/id/eprint/49776/7/Alan%20A%20J%20Taylor%20Thesis%20Final_Red.pdf
11. “The Physics of Tremolo” — Hedberg, *Theatre Organ* (1987). https://journals.shareok.org/theatreorgan/article/download/4206/4185
12. “Effective Tremolos” — E. S. Pratt, *Theatre Organ*. https://journals.shareok.org/theatreorgan/article/download/4021/4000/3954
13. “Hauptwerk Installation and User Guide,” version 9.0.1.019 — Milan Digital Audio. https://downloadhauptwerk.com/documents/hw9/HauptwerkInstallationAndUserGuide.pdf
14. “Hauptwerk Custom Organ Design Module User Guide,” version 9.0.1.019 — Milan Digital Audio. https://downloadhauptwerk.com/documents/hw9/HauptwerkCustomOrganDesignModuleUserGuide.pdf
15. “03 – Reed (lingual) pipe physics and what it means for Schwellwerk” — Schwellwerk research note, synthesizing cited reed-pipe measurements and literature. Internal: `03-reed-pipe-physics.md`.
16. “GrandOrgue ODF definition,” Tremulant objects — GrandOrgue help source. Local source: `~/dev/external/grandorgue/help/grandorgue.xml`.
17. “Mode d’emploi GrandOrgue 2018” — French GrandOrgue ODF guide (PDF). https://ekladata.com/46oT5pb94Q8CcS97Vg3Lpu-A1-8.pdf
18. GrandOrgue source: `GOSoundProviderSynthedTrem.cpp`, `GOSoundTremulantTask.cpp`, `GOSoundWindchestTask.cpp`. https://github.com/GrandOrgue/grandorgue
19. GrandOrgue source: `GOSoundingPipe.cpp`, `GOWindchest.cpp`, `GOSoundProvider.cpp`. https://github.com/GrandOrgue/grandorgue
20. “Tremulant pitch modulation” — GrandOrgue GitHub discussion #2332. https://github.com/GrandOrgue/grandorgue/discussions/2332
21. “Tremulants” — Andrea Bonzi, Hauptwerk. https://www.hauptwerk.andreabonzi.it/Pagine/TERZAPAGINA_004_english.html
