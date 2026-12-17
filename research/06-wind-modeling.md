# Computational modeling of organ wind systems

## Summary

Organ wind is not a static gain control. It is a coupled, distributed pneumatic network whose local pressure changes when pallets open and close, and those transients reach each pipe through ducts, reservoirs, chests, channels, and the pipe foot. Measurements and numerical studies show that wind-trunk length and layout can dominate the transient response; the key state for a sounding pipe is therefore its *foot pressure*, not a single global “wind pressure” value [1, 2]. A musically credible model needs at least a supply source, compliant regulator(s), resistive/inertive trunks, a windchest volume, pallet conductance, and a per-pipe foot impedance.

The practical sweet spot for Schwellwerk is a real-time lumped-parameter model, calibrated by organ-specific measurements and solved as a small, stable network at an audio/control rate. It should track absolute gauge pressure and mass/volume flow, derive each open pallet’s load from the pipes it feeds, and expose local pressure to the sampler. For sampled sound, pressure-driven amplitude and pitch modulation should be fitted per pipe/rank when data exists; a physically motivated fallback is frequency resampling plus smooth level scaling, with optional low-order spectral-envelope adjustment. Do not run CFD in the audio path: high-fidelity LES of one pipe has required hundreds of thousands of cells and about 23 hours for 0.5 seconds simulated time [3].

The central engineering opportunity is to make the model *measurable and identifiable*: store topology and physical parameters in organ data, record pressure/flow at key nodes, then fit parameters to measured step and registration transients. Hauptwerk already offers an Advanced Edition wind supply model advertised as real-time and fluid-dynamics-based, but the public guide reveals the user-facing conceptual model rather than its full equations or solver [4, 5]. Schwellwerk can improve on opaque global emulation by providing explicit, auditable networks and per-pipe sensitivity curves.

## Detailed findings

### 1. What the physical system is doing

For a flue pipe on a slider chest, a typical path is blower → reservoir/regulator → trunk → pallet box → pallet opening → tone channel → open slider hole → pipe foot → flue and resonator. A reservoir stores wind and regulates pressure; weights or springs load its moving top. Blower pressure, trunk dimensions, regulator characteristics, and simultaneous pipe demand all shape the pressure waveform arriving at the foot [6, 7].

The relevant coupling is bidirectional. When a pallet opens, the pipe draws flow; the local pressure dips, a pressure wave propagates through the channel and trunk, and the reservoir/source responds. At the pipe, flow through the foot and windway excites a jet at the flue, which couples to the resonator. Changing flow can also cause reflected waves at boundaries. Carlsson’s GOArt-associated thesis reports measurements and numerical simulations, identifies trunk length as a particularly strong influence on pallet-box pressure, and notes that sensitive key attack/release can influence tone-channel transients even when the larger pallet-box pressure is less directly controlled by the player [1]. This argues against treating wind as a uniform, instantaneous scalar.

Different organs can deliberately favor different “wind characters”: stiff/stable supply, audible sag under heavy registration, slow recovery, or channel-specific interaction. Fraunhofer IBP’s wind-system work focuses on sizing and evaluating the maximum consumption, bellows, roller valves, and trunks with a physical model; its research on open wind systems emphasizes system design rather than simply adding a generic modulation effect [8, 9]. Organ layout is therefore part of the instrument’s expressive behavior, not just engineering plumbing.

### 2. A useful electrical-analog vocabulary

Use gauge pressure \(p\) (Pa) as voltage, volumetric flow \(q\) (m³/s) as current, pneumatic resistance \(R\) as electrical resistance, inertance \(L\) as inductance, and compliance \(C\) as capacitance. Around an operating point, a duct/resistance has a pressure-flow relation such as

\[
\Delta p = Rq \quad\text{(linearized)}, \qquad
\Delta p = Kq|q| \quad\text{(turbulent/orifice approximation)}.
\]

For a circular duct of length \(\ell\), area \(A\), and air density \(\rho\), the low-frequency inertance is approximately

\[
L = \frac{\rho \ell}{A}, \qquad \Delta p_L = L\frac{dq}{dt}.
\]

For a rigid volume \(V\) containing air, small-signal compliance is

\[
C_a = \frac{V}{\rho c^2}, \qquad \frac{dp}{dt}=\frac{q_\text{in}-q_\text{out}}{C_a},
\]

with density \(\rho\) and sound speed \(c\). This is the pneumatic analogue of a capacitor. It captures pressure storage, though a real bellows’ moving panel usually adds much larger, nonlinear compliance and mechanical resonance. These lumped equations are not a substitute for full compressible-flow acoustics at all frequencies: they model the low-frequency supply and envelope behavior relevant to musical wind modulation. Distributed wave propagation can be approximated by several duct sections (a ladder network) when trunk delay/reflections matter [1, 2].

For a network node \(i\), conservation is

\[
C_i\dot p_i = \sum_j q_{ji}-\sum_k q_{ik}-q_{\text{loads},i}.
\]

For an edge between nodes \(i\) and \(j\), a practical nonlinear flow law is

\[
L_{ij}\dot q_{ij}=p_i-p_j-R_{ij}q_{ij}-K_{ij}q_{ij}|q_{ij}|.
\]

The linear term represents viscous losses; the quadratic term captures turbulent/minor losses. An organ pipe is not simply a fixed resistance: its effective demand changes with pressure, pipe geometry, and whether its pallet is open. Orifice flow offers a useful baseline:

\[
q_\text{pallet}=C_d A_\text{eff}(x)\operatorname{sgn}(\Delta p)
\sqrt{\frac{2|\Delta p|}{\rho}},
\]

where \(A_\text{eff}(x)\) is the pallet’s time-varying opening area and \(C_d\) is a discharge coefficient. For sound synthesis, the physical flow need not be perfect; pressure response and transients need calibration.

### 3. Reservoirs are mechanical as well as pneumatic

A weighted reservoir has a moving top panel. If \(x\) is panel displacement (positive as the reservoir expands), \(A_b\) its effective area, \(m\) moving mass, \(k\) effective spring stiffness, \(b\) damping, \(F_0\) preload/weight force, and \(p_b\) pressure below the panel, a simplified force balance is

\[
m\ddot x+b\dot x+kx = A_b p_b-F_0.
\]

Its volume is \(V_b(x)=V_0+A_bx\) over the working range. Reservoir gas compliance and panel motion together determine pressure; flow into/out of the reservoir changes gas mass, while panel movement changes volume. A robust implementation can model a bellows as a mechanical state driven by pressure and load, with airflow mass balance:

\[
\frac{d}{dt}\left(\frac{p_\text{abs}V_b(x)}{RT}\right)
= \dot m_\text{in}-\dot m_\text{out}.
\]

For low-pressure organ wind, an isothermal approximation is usually adequate over slow musical transients; use absolute pressure in the gas law, even though user-facing pressure is gauge pressure. A weighted reservoir is near constant-force over its travel; a spring-loaded reservoir’s pressure changes approximately with displacement. A blower may be modeled as a pressure-flow curve \(p_s(q,\omega)\), with speed \(\omega\) either fixed or controlled. Add a first-order motor/controller state if speed regulation is relevant. This prevents the unrealistic assumption that a blower is an ideal infinite source.

The literature and builder descriptions support several distinct response mechanisms: reservoir oscillation (Fraunhofer’s 2007 report gives typical bellows oscillation frequencies around 3–10 Hz), trunk resonances and propagation, and local channel transients [2, 7]. A single pressure-following low-pass cannot reproduce all of them, but a handful of states can.

### 4. Trunks, windchests, pallets, and pipe feet

**Trunks.** Divide long trunks into one or more inertance/resistance sections with intermediate compliance nodes. The simplest one-section trunk gives pressure lag and flow inertia; multiple sections give controllable resonances and reflections. Carlsson specifically reports strong dependence on trunk length [1]. If geometry is known, derive \(L\) from \(\rho \ell/A\), estimate resistance from measured steady pressure drop, and fit losses. If data is sparse, use 2–4 sections per major supply path rather than modeling every centimeter.

**Windchest/pallet box.** Treat each chest or division as a pressure node with gas volume compliance. Multiple chests should not automatically be merged: their separate trunks and regulators are part of the organ’s behavior. Each chest sees total demand from opened pallets. The pressure may be sufficiently uniform at low frequency for one node per chest, but a broad or long chest can be subdivided, especially when pipe placement affects pressure. Węgrzyn’s study of pipe placement on a windchest underlines that location can matter [10].

**Pallets.** Pallet opening is a control input, not an instantaneous binary state. Use key/pallet attack and release curves (or measured area-vs-time) to ramp effective area. This permits attack-rate-sensitive pressure dips and avoids numerical discontinuities. A channel may aggregate one or more pallets, depending on tracker/action design. The key-release pressure wave can be musically relevant; GOArt-related work found channel transients susceptible to sensitive fingering [1].

**Pipe foot.** The foot is a restriction and a volume with an inertance/compliance of its own. In the 2022 time-domain pipe study, the pipe foot was coupled upstream to a windchest reservoir and downstream to the mouth/window; the authors write pressure/velocity equations across the foot and show that foot pressure is dynamically distinct from reservoir pressure [11]. A foot state is thus a valuable per-pipe (or per-pipe-class) intermediate pressure \(p_f\):

\[
C_f \dot p_f = q_\text{pallet}-q_\text{mouth},\qquad
L_f\dot q_f = p_\text{chest}-p_f-R_fq_f-K_fq_f|q_f|.
\]

The exit/mouth load can be represented by a calibrated nonlinear flow law or a lookup table. For thousands of pipes, do not give every pipe a detailed independent ODE unless needed. A practical hierarchy is one chest node, optional channel nodes, plus per-active-pipe foot response with rank/pipe parameters, instantiated only while notes sound.

### 5. Sampled pipes: pressure-to-sound mappings

Wind pressure changes affect at least three perceptual dimensions: loudness, pitch, and spectrum. Controlled measurements of wooden flue pipes show fundamental frequency rises with increasing windchest pressure; in the cited experiment the measured pressures were 588, 716, 814, and 941 Pa, with higher-pressure conditions also increasing higher-harmonic levels [12]. The exact sensitivity depends on construction, voicing, scaling, register, and operating pressure. A cited study of pitch/level changes due to wall resonances reports changes up to roughly 20 cents and substantial level changes in the examined pipe context [13]. Therefore a single universal pressure-to-cents coefficient is not defensible.

Pressure drives the jet speed approximately as \(U\sim\sqrt{2\Delta p/\rho}\) across the flue, but the resulting oscillation frequency and acoustic output depend on feedback between jet and resonator; the pipe is a self-excited oscillator, not a passive linear resonator [14, 15]. For small excursions around reference pressure \(p_0\), a useful local mapping is:

\[
\Delta c = S_c\Delta p \quad(\text{cents}), \qquad
g = \left(\frac{p_f}{p_0}\right)^{\alpha},
\]

where \(S_c\) (cents/Pa) and \(\alpha\) are fitted. Equivalently \(f/f_0=2^{\Delta c/1200}\). If the pipe’s measured data is available, fit monotone splines or small lookup tables for cents, RMS gain, and spectral-envelope tilt versus pressure. Include hysteresis/lag only if measurements justify it; attack/release coupling may create dynamic dependence beyond static curves.

**Pitch via resampling.** For a sample recorded at \(p_0\), modulate read rate by \(r=2^{\Delta c/1200}\). Smooth \(\Delta c\) to avoid zippering; interpolate using the engine’s high-quality resampler. This shifts pitch and all partials coherently, which is a reasonable approximation for small wind excursions. But it alters duration and can move attack/release sample landmarks; decouple sustain-loop playback from transient segments, and keep the modulator phase-continuous. For substantial modulation, use multiple recorded pressure layers or a pitch-preserving method, though the latter may smear transients.

**Amplitude.** Apply a smooth pressure-to-gain curve, not necessarily proportional to pressure. Since acoustic power can increase nonlinearly and different pipes respond differently, calibrate \(\alpha\) per pipe/rank or derive per-note values by regression. Clamp safely at the measured range; extrapolation can yield unnatural loudness or unstable sound.

**Spectrum.** A low-order spectral correction can represent brightness changes: e.g. one or two shelves/tilt parameters indexed by \(p_f\), applied to the sustained component. One pole/zero or a few band gains are cheap; avoid overfitting noisy spectra. Preserve phase and avoid fast filter coefficient jumps. Better still, when sample sets include multiple wind-pressure recordings, crossfade layers based on pressure and use pitch/gain corrections only for interpolation between layers.

### 6. What can be learned from Hauptwerk

Hauptwerk’s Version 6 feature sheet describes a “complex real-time physical model” using fluid-dynamics principles to model air pressures and flows through parts of the wind system [4]. Its Installation and User Guide says the wind supply model is available in Advanced Edition, and that wind-supply visualization/indicators are part of the feature [5]. The Custom Organ Design Module guide says most of the wind model is calculated/generated automatically, with a small number of important parameters supplied to adjust behavior [16]. Public product descriptions and sample-set virtual consoles show user-adjustable supply to bellows and windchests [17, 18].

This is useful product precedent, but the manuals accessed here do not disclose the integrator, full equations, solver timestep, stability strategy, or exact mapping from foot pressure to pitch/amplitude. Forum discussion indicates that users can turn wind modeling off and adjust “pitch sag” behavior [19]. This suggests practical systems may separate global wind simulation from per-pipe modulation parameters or mix simulation with sample-set tuning. Do not present guessed Hauptwerk internals as established facts.

### 7. CFD: reference instrument, not real-time engine

CFD is valuable offline for understanding geometry and generating reduced-order models. The 2024 Sensors study used OpenFOAM LES for a stopped Bourdon pipe, 176,600 cells, a 20 μs timestep, and 0.5 seconds of simulated time; reported runtime was about 23 hours on a Threadripper 2950-X. Simulated resonator modes agreed reasonably with measurement (first mode 102 Hz vs 104.9 Hz; modes II–VII mostly within about 0.4–1.3%), but the model missed parts of the mouth-edge harmonic source and showed sensitivity to mesh, boundaries, and actual flue irregularities [3]. That is compelling evidence both for CFD’s explanatory value and its unsuitability as a real-time component.

Organ-specific CFD should be used to estimate local flow coefficients, understand pipe-foot geometry, and create training/validation cases for reduced models. The Fraunhofer IBP/Stuttgart research program likewise combines organ-building and computational tools for pipe and wind-system design [8, 20]. A hybrid approach—physics-based low-order network plus empirically corrected parameters—should beat attempting to carry a full CFD solver into a VPO playback callback.

## Implications for Schwellwerk

### Proposed model: a real-time pneumatic graph

Represent the organ as a directed graph of pressure nodes and flow edges. Nodes carry compliance; edges carry inertance and nonlinear resistance. Support component templates: blower, weighted/spring reservoir, trunk segment, chest, channel, pallet/orifice, and pipe-foot. The organ definition supplies topology and known geometry; an editor exposes physical parameters and calibration controls.

**State vector:** per pneumatic node \((p_i)\), per inertive edge \((q_e)\), per active reservoir \((x,\dot x)\), and per active pipe foot \((p_f,q_f)\). Keep pressures gauge-valued internally for convenient regulation, converting to absolute for gas-law calculations. Use double precision for network states if practical; audio interpolation can be float.

**Continuous equations:** use node mass balance, edge momentum/loss equations, and reservoir force/mass equations given above. For steady operating points, initialize pressures and flows from a DC network solve rather than starting every node at zero. Implement the source as either a pressure-flow curve or controlled blower with speed state. Add a maximum flow/saturation limit to avoid unphysical behavior on extreme registrations.

**Solver and update rate:** the network is low-frequency relative to audio. Run at a fixed control rate (e.g. 1–4 kHz) with semi-implicit/trapezoidal integration for inertance/compliance states; interpolate pressure to audio rate with a short smooth ramp. For very large organs, evaluate a 500 Hz base rate plus event-triggered substeps on key/pallet edges, measuring CPU before choosing defaults. Explicit Euler may be adequate for slow, heavily damped nodes but can become unstable when \(L/C\) resonances are fast; use implicit/structure-preserving integration or constrain timestep from the fastest modeled mode. Put hard physical bounds on reservoir travel and pressure.

**Flow aggregation:** note events update pallet areas. For each chest, sum active pipe demand using per-pipe flow curves (or rank-level curves scaled by pipe size), then pass aggregate load into network. Avoid evaluating all pipes each sample: update active-pipe demands only, and aggregate once per control tick. Per-pipe pressure taps use the appropriate channel/chest pressure plus a compact foot filter. This gives realistic inter-note interaction without a global all-notes “sag” effect.

**Sample coupling:** at each audio block, read \(p_f(t)\); compute smoothed pressure ratio \(u=p_f/p_0\); map through per-pipe/rank calibration:

\[
\Delta c = F_c(u),\quad G=F_g(u),\quad
\mathbf{h}=\mathbf{F}_s(u).
\]

Use \(\Delta c\) to modulate resampling ratio, \(G\) for gain, and \(\mathbf h\) for a small spectral correction. The calibration asset should carry reference pressure, valid operating range, pressure sensitivity, response latency, and confidence. Where recordings exist at several pressures, use a multidimensional layer crossfade. Separate pressure dynamics from sample-set tremulant: wind supply can cause correlated multi-pipe behavior, while a tremulant may be rank-specific and deliberately shaped.

### Cost estimates and scale

For a representative organ with 8 source/regulator states, 20 trunk segments, 10 chest/channel nodes, and 500 active pipes, a direct network has roughly 40 node/edge states plus up to 1,000 compact foot states. At 1 kHz, even several hundred arithmetic operations per active component is on the order of a few million simple operations per second; a modern desktop CPU should handle this comfortably, subject to measurement and vectorization. At 48 kHz the sound-side work is 500 active voices × (one pressure interpolation, gain, resampling increment, and optional low-order filter), a modest addition to sampler cost. Cost scales with active pipes, not total organ pipe count, if inactive pipe feet are omitted.

The largest risks are not raw FLOPs but solver stability, integration across disparate time constants, parameter availability, and interaction with the audio thread. Keep the solver on a dedicated non-real-time/control worker where possible, publish a preallocated pressure buffer atomically, and never allocate or lock in the audio callback. For small systems, a fixed control update inside the audio engine can be safe if measured worst-case time is bounded. Expose a “quality” setting only if it maps to meaningful network fidelity (e.g. trunk subdivision), not arbitrary CPU modes.

### Calibration and validation plan

1. **Measure steady state:** reference wind pressure, pressure drop at each trunk/chest, approximate blower flow curve, reservoir pressure vs travel, and pipe flow by rank or representative pipe.
2. **Measure transients:** pressure at reservoir, chest, and representative foot during single-pipe attacks/releases, simultaneous chord onset, registration changes, and repeated notes. Synchronize with key/pallet event timing. Sample pressure at ≥1 kHz for low-frequency behavior; faster if resolving acoustic-frequency coupling.
3. **Fit components in order:** estimate DC resistances from steady drops; fit reservoir compliance/mass/damping to pressure/travel response; fit trunk inertance/loss from transient delays/ringing; fit chest and foot dynamics last. This reduces parameter ambiguity.
4. **Fit sound response:** record isolated pipes at several steady pressures (and pressure steps if feasible), then extract cents, loudness, spectral envelope and attack timing. Fit monotone pressure maps, held-out validation per rank and register.
5. **Validate musical cases:** compare pressure and output for block chords, repeated notes, pedal/full-organ registration, attack/release timing, and different network topologies. Include an explicit bypass and A/B controls.
6. **Use CFD selectively:** test a few representative foot/mouth geometries offline to improve flow coefficients and pressure-to-sound priors. Confirm against measurements; the 2024 LES results show discrepancies can persist despite substantial computation [3].

## Open questions

- Which acoustic signature is desired for each historical/style family: stable wind, dynamic sag, trunk resonance, or responsive “breathing”? The model should preserve organ-specific diversity, not impose one aesthetic.
- What calibration data will sample-set creators provide? Minimum useful package: topology, reference pressures, steady pressure-drop points, pressure transient recordings, and per-pipe/rank pitch/level sensitivity.
- How should pressure and sample dynamics interact for layered ranks, couplers, tremulants, and recorded tremulant samples? Avoid double-counting effects already embedded in recordings.
- When does each windchest need spatial subdivision? Pipe placement studies suggest differences, but thresholds for model complexity require empirical comparison [10].
- Does sound-pressure sensitivity generalize enough within ranks to infer missing pipes, or are per-pipe curves necessary? Organ-builder voicing, scaling, and wall construction likely limit universal fits.
- What is the best real-time integration strategy under extreme parameter ranges? Benchmark implicit and semi-implicit methods, especially for stiff reservoirs and short trunks.
- Should a “wind model” be a fixed playback feature, a controllable performance effect, or an organ authoring tool? The sample-set author should be able to distinguish measured behavior from artistic tuning.
- Can remote pressure sensors and user recordings support optional system identification? A guided calibration workflow could make sophisticated modeling feasible without expert manual parameter entry.

## Sources

1. Tobias Carlsson, **“On Dynamic Behaviour of Wind Systems for Pipe Organs”**, Chalmers University of Technology, doctoral thesis (2002). https://research.chalmers.se/en/publication/579
2. J. Angster et al., **“Design of New Wind Systems for Pipe Organs”** (Fraunhofer IBP report/manuscript). https://publica.fraunhofer.de/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/download
3. Paolo Bordoni, Piotr Odya, Józef Kotus, Bożena Kostek, **“Sounding Mechanism of a Flue Organ Pipe—A Multi-Sensor Measurement Approach”**, *Sensors* 24(6), 1962 (2024). https://pmc.ncbi.nlm.nih.gov/articles/PMC10974865/
4. Hauptwerk, **“Version 6.0 Features Data Sheet”**. https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf
5. Hauptwerk, **“Installation and User Guide”**. https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2022/01/HauptwerkInstallationAndUserGuide.pdf
6. Organ Historical Society, **“Organ Wind”**. https://organhistoricalsociety.org/OrganHistory/works/works06.htm
7. EuroRegio 2016, **“Pipe Organ Wind Supply”** conference paper. https://documentacion.sea-acustica.es/storage/publicaciones/29_01.pdf
8. Fraunhofer IBP, **“Wind Supply System”**. https://ibp.fraunhofer.de/en/Expertise/Acoustics/Musical-Acoustics/wind-supply-system.html
9. Fraunhofer IBP, **“Advanced Wind Systems”**. https://ibp.fraunhofer.de/en/Expertise/Acoustics/Musical-Acoustics/advanced-wind-systems.html
10. D. Węgrzyn, **“Problem of Placing the Organ Pipes on the Windchest”** (2019). https://bibliotekanauki.pl/articles/128020.pdf
11. G. Villegas Curulla et al., **“Incorporating the wind-chest reservoir and a foot model to the organ pipe time domain simulation”** (CFA 2022). https://hal.science/hal-03848289v1/file/CFA2022_Comm286.pdf
12. **“Influence of Wood and Thickness of Back Wall of Wooden Organ Pipe and Air Pressure in Windchest on Sound”**. https://mdpi.com/app14177897
13. **“Pitch and level changes in organ pipes due to wall resonances”**, *Journal of Sound and Vibration*. https://sciencedirect.com/science/article/pii/S0022460X03006436
14. J. Angster, P. Rucz, A. Miklós, **“Acoustics of Organ Pipes and Future Trends in the Research”**, *Acoustics Today* (2017). https://acousticstoday.org/wp-content/uploads/2021/08/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf
15. A. Hirschberg et al., **“Sound production by organ flue pipes”**, *Journal of the Acoustical Society of America* 60(4) (1976). https://pubs.aip.org/jasa/article/60/4/926/675107/Sound-production-by-organ-flue-pipes
16. Hauptwerk, **“Custom Organ Design Module User Guide”**. https://hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkCustomOrganDesignModuleUserGuide.pdf
17. Hauptwerk, **“Virtual console of the Bätz organ of Zeist”**. https://hauptwerk.nl/speeltafelbatzzeisten.php
18. Hauptwerk, **“Virtual console of the Eeken organ of the Hervormde Kerk of Hoogblokland”**. https://hauptwerk.nl/speeltafelhoogbloklanden.php
19. Organ Forum, **“Can you turn off the wind emulation in Hauptwerk?”** https://organforum.com/forums/forum/electronic-organs-midi/classic-church-electronic-organs/50639-can-you-turn-off-the-wind-emulation-in-hauptwerk
20. J. Angster et al., **“25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart”** (ISMA 2019). https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf
21. **“Starting transients of flue organ pipes in relation to pressure rise time”**, *Journal of the Acoustical Society of America*. https://doi.org/10.1121/1.403653
22. **“Experimental jet velocity and edge tone investigations on a foot model of an organ pipe”**, *Journal of the Acoustical Society of America*. https://pubmed.ncbi.nlm.nih.gov/19640052/
