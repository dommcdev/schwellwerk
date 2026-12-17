# Deep dive: wind pressure, pitch, spectrum, noise and regime changes in flue pipes

**Scope.** This note isolates the response of flue-pipe sound to *driving pressure*, including steady pressure sweeps and pressure transients. “Pressure” is not one interchangeable quantity: chest gauge pressure, pipe-foot pressure, pressure immediately below the languid, and the pressure drop across the flue are different measurements. The distinction is essential when comparing papers or voicing reports. The companion wind-system note (06) concerns the network that delivers pressure; this note concerns what the pipe does with it.

**Evidence labels:** **Measured** means a reported experiment or field measurement; **derived** means arithmetic or a consequence of a stated model; **reported practice** means a voicer/building account; **proposed** means a Schwellwerk design recommendation. Unless specified otherwise, pressures are gauge pressure. Conversion: 1 mm H₂O = 9.80665 Pa; 1 cm H₂O = 98.0665 Pa.

## Findings in brief

1. **There is no general pressure-to-cents coefficient.** Pressure changes jet speed and operating point, but the oscillation is a nonlinear jet–labium–resonator feedback system. Pipe pitch may move smoothly over one interval and then jump to another regime; the curve depends on geometry, foot losses, temperature, and sweep direction. The sources assembled here do not provide a defensible cross-population regression in cents/mm H₂O.
2. **A smooth local slope can exist, but it is pipe-specific.** Colin Pykett reports a measured curve for one pipe (F below middle C): silence at low pressure, a roughly linear pitch-versus-pressure segment once speaking, then abrupt overblowing. His published text does not expose numerical points or enough setup metadata to digitize a slope responsibly.
3. **Spectral response is not just level scaling.** Pressure can alter partial balance and noise, and may change the oscillation regime. Conversely, the 2016 “dynamic pipe” experiment reporting unusually pressure-stable pitch is a *blown-open free-tongue* construction, not a conventional flue pipe; it is a useful contrast, not evidence that ordinary flues have the same stability.
4. **Transient and steady-state pressure response are different experiments.** A slow ramp can yield a different attack, early partial sequence, or mode capture from a step/fast ramp at the same final pressure. Hysteresis is physically plausible and has been reported for regime transitions in flue-like instruments, but this search did not establish a robust hysteresis width dataset for conventional organ pipes across pipe types.
5. **“More pressure makes the pipe sharper/louder” is a tendency, not a universal transfer function.** It is a useful voicing rule of thumb, but pressure location and geometry matter, and pressure can also flatten a particular measured operating segment, destabilize speech, or trigger a jump.

## Pressure quantities and comparison traps

The ideal jet estimate \(U_j \approx \sqrt{2\Delta p/\rho}\) uses the pressure drop that accelerates the jet, not automatically the chest gauge reading. If the toe is restrictive, a substantial part of chest pressure is lost before the foot/languid. A paper reporting windchest pressure cannot be directly compared with a voicer’s “pressure the pipe speaks on” unless the measurement locations and toe/flue geometry are known. The open-/closed-toe debate documented in research note 04 is a concrete example: equal chest pressure does not mean equal foot pressure or equal jet speed.

For air density \(\rho \simeq 1.2\rm\,kg\,m^{-3}\), the ideal speed at a pressure drop of 700 Pa is about 34.2 m/s (**derived**, ideal Bernoulli estimate). This is not a measured exit speed and ignores contraction and losses. A pressure ratio does not map linearly to speed: doubling \(\Delta p\) raises ideal speed by \(\sqrt{2}\), about 41%, rather than 100%.

### Quantitative evidence ledger

| Evidence | Pipe / apparatus and pressure definition | Operating range and reported result | What can safely be concluded |
|---|---|---|---|
| **Measured, conventional-pipe pitch curve (one pipe)** — C. Pykett, “The physics of voicing organ flue pipes,” section/figure on wind pressure and pitch; companion “How the Flue Pipe Speaks,” Fig. 7 | A flue pipe sounding the F below middle C; the account calls the independent variable wind pressure. The accessible text does not specify exact pressure tap, pipe construction/scale, temperature, microphone/pitch method, or the plotted numerical coordinates. | Pipe is silent below a speaking threshold; above threshold, steady-state fundamental frequency is “accurately linear” against pressure over a range; beyond a critical pressure, an open pipe starts speaking at octave and twelfth virtually simultaneously. No numerical slope or threshold is given in accessible text. | Direct qualitative evidence for a piecewise curve, not a universal coefficient. Do not digitize or infer cents/mm without the original graph axes/data and setup. Open-pipe octave+twelfth transition is distinct from stopped-pipe twelfth overblowing. |
| **Measured, conventional pipes under changing pressure** — A. Danihelová et al., “Influence of Wood and Thickness of Back Wall of Wooden Organ Pipe and Air Pressure in Windchest on Sound,” *Applied Sciences* 14(17), 7897 (2024), DOI 10.3390/app14177897 | Wooden pipes; spectra recorded at four windchest pressures. The paper’s factor is windchest pressure, not necessarily foot pressure; material and back-wall thickness are also varied. | 588, 716, 814, 941 Pa (about 60.0, 73.0, 83.0, 96.0 mm H₂O; **derived conversions**). The study reports pressure-dependent sound/spectral changes and emphasizes interaction with wood/back-wall conditions. | Useful controlled pressure grid, but not a universal pressure-to-pitch dataset. Pressure, construction and wall resonance are coupled factors; isolate the relevant pipe/pressure plots before fitting. Source: https://www.mdpi.com/2076-3417/14/17/7897 |
| **Measured, pressure-stable *non-flue* comparator** — P. Rucz, J. Angster, A. Miklós, “Examination of a novel organ pipe construction with blown open tongue,” DAGA 2016 | Three experimental wooden resonators driven by a blown-open free tongue; model wind system with blower, roller valve, bellows, duct and windchest; pressure tank/pipe foot sensor, microphones, laser vibrometer; 40 kHz acquisition. This is not a labial flue pipe. | Windchest adjusted 50–1100 Pa; reference \(p=400\) Pa. Stable sound minimum about 200 Pa for pipes 2–3, about 260 Pa for pipe 1 (near threshold, slow/unstable attack). Fundamental stayed within ±3 cents across the playable range; fundamental amplitude rose 12–15 dB with pressure. Spectral centroid increased substantially with pressure. Attack took about 20–50 periods. | Strong counterexample to the careless proposition that all wind-driven organ pipes must sharpen substantially with pressure. It does **not** quantify ordinary flue-pipe sensitivity; the tongue-resonator oscillator is a different excitation mechanism. Full text/search result and PDF: http://pub.dega-akustik.de/DAGA_2016/data/articles/000309.pdf |
| **Measured, pressure-dependent wall/resonance effect** — “Pitch and level changes in organ pipes due to wall resonances,” *Journal of Sound and Vibration* (2004), DOI/article PII S0022460X03006436 | Wooden organ-pipe wall resonance context; cited in research note 06. | The first-pass note reports changes up to roughly 20 cents and substantial level change in the examined context. Exact specimen, pressure grid, and whether that maximum is a pressure-only contrast need verification in the original full text. | Treat 20 cents as a study-specific reported maximum, not a pressure slope. Wall resonance can confound attribution of pitch/level changes to jet pressure alone. |
| **Measured transient-pressure cases** — A. Nolle & T. Finch, “Starting transients of flue organ pipes in relation to pressure rise time,” *JASA* 91(4) (1992), 2190–2202, DOI 10.1121/1.403653 | Adjustable flue-pipe experiment with controlled/reproducible supply-pressure rise profiles (as summarized by Castellengo); transient records linked to pressure rise time. | The first-pass source note gives illustrative attacks of approximately 160, 45 and 26 ms for three pressure-rise/transient cases, measured from pallet opening to steady pressure. These are not a general range or solely an intrinsic pipe time constant. | Ramp time is an independent input. Do not infer steady pressure sensitivity from a transient sweep or equate measured speech time with a fixed envelope parameter. DOI: https://doi.org/10.1121/1.403653 |
| **Measured / visualized onset flow** — W. E. A. Mahu et al., “Attack transient of a flue organ pipe,” 1993, pp. 163–171, DOI 10.1007/978-94-011-2090-6_17 | Flow visualization and internal-pressure observations during onset. | A fast pressure rise produces stronger initial pressure buildup from volume injection and impulsive vortex shedding when the jet reaches the labium. With slower rise the initial response is weaker; jet can initially deflect outward and miss the labium. | Two attacks reaching the same nominal final pressure need not share the same trajectory or early spectrum. The onset may begin in a different aerodynamic state. |
| **Analytical/experimental regime study** — M. Castellengo et al., “Acoustical Analysis of Initial Transients in Flute Like Instruments,” 1999 | Adjustable pipe with variable cut-up and flue width; model emits first three modes under steadily increasing pressure and compares transient calculations with measurements. Includes underblown, normal and overblown regimes. | The paper relates the underblown regime to a characteristic “chiff” interpretation; detailed pressure values and geometry are not recovered in this search pass. | Regime-specific transient spectra matter; a single attack-noise layer cannot stand in for pressure-dependent mode growth. PDF: https://www.lam.jussieu.fr/Membres/Castellengo/publications/1999a1-Flute%20transients%20Analysis.pdf |
| **Measured/voicer report, qualitative** — INNOSOUND final report summary, EU project 222104 | Several flue-pipe geometries/voicing configurations; report discusses toe/foot opening, foot pressure, jet speed, spectra, attack and practical voicing. | Reports unstable regions with strong partial drops and pitch shifting during attack, in some cases taking seconds to settle at the intended fundamental. Open-foot pipes were more sensitive to pressure fluctuations/overblowing in the reported comparison; restricted-foot voicing tended to produce more noise. No population slope table. | Supports discontinuities and geometry-dependent noise/sensitivity; do not generalize the relative ranking beyond the tested configurations. https://cordis.europa.eu/project/id/222104/reporting |
| **Reported practice and measured single-pipe example** — Steenbrugge, “Flow acoustical determinants of historic flue organ pipe voicing practices,” ISMA 2010; McNeil voicing accounts | Historic/practice dimensions and flow/voicing parameters; pressure regimes differ widely by instrument. | Pressure examples across historical organs span roughly 40–109 mm H₂O in research note 04, but these are instrument/division pressures, not a controlled same-pipe sweep. | Historical pressure ranges establish operating diversity, not pitch-response curves. Style labels cannot substitute for pipe-level measurement. |

## Pitch versus pressure: what is and is not established

### Observed shape and thresholds

Pykett’s individual F-pipe plot is unusually important because it directly contradicts a simplistic globally linear law. Its reported shape has at least three regions:

1. **Below speech threshold:** no sustained pipe oscillation.
2. **Ordinary speaking region:** small, approximately linear steady pitch change with pressure for that specimen and interval.
3. **Critical transition:** abrupt change of oscillation regime (for the open specimen, octave and twelfth components/oscillations appear).

This should be represented as an observed qualitative curve only. The page does not provide numerical datapoints in text, and the axis values/measurement configuration were not retrievable in this pass. It would be false precision to quote a cents-per-mm value from it.

At transition, “pitch” itself needs a definition. A spectrum can show new strong partials while the fundamental remains momentarily present; a pitch tracker may report the old mode, the new mode, or an octave/twelfth error depending on the time window. State-transition annotation should include modal/partial amplitudes and temporal stability, not only one scalar \(f_0\).

### Why conventional pressure laws do not normalize cleanly

The jet speed approximation \(U\propto\sqrt{\Delta p}\) does not imply \(f\propto U\). Jet travel delay, edge interaction, acoustic feedback phase and resonator loading jointly set the oscillation. The flue-pipe operating parameter often called Ising’s voicing number combines pressure, flue depth, cut-up and frequency; research note 04 gives one convention:

\[
I=\frac{\sqrt{2PD/(\rho H^3)}}{f},
\]

with \(P\) in Pa, flue depth \(D\), cut-up \(H\), density \(\rho\), and frequency \(f\). This is a geometry- and pitch-dependent descriptor, not a calibrated pressure-to-cents law. Normalizing pressure curves by \(I\) might align thresholds only if the convention, dimensions, effective foot pressure, and regime are consistent; no validated collapse of measured pitch curves onto one universal response was found.

Potential normalizations and their limits:

| Candidate normalization | Definition | Status |
|---|---|---|
| Relative pressure | \(r_p=p/p_0\) or \((p-p_0)/p_0\) | **Proposed** for within-pipe interpolation. Dimensionless, but does not remove geometry, toe loss, regime, or absolute-pressure/air-density effects. |
| Ideal jet-speed ratio | \(r_U=\sqrt{\Delta p/\Delta p_0}\) | **Derived** from Bernoulli only. Useful for a first-order flow coordinate; not a frequency law. |
| Cents response | \(\Delta c=1200\log_2(f/f_0)\) | **Derived** from measured frequencies. Report alongside Hz so comparisons are pitch-independent. Fit only within one stable regime and one pressure-tap convention. |
| Ising number | \(I\) above | **Derived descriptor** from cited formulation. No evidence here that \(f/f_0\), harmonic amplitudes, or thresholds become universal functions of \(I\) alone. |
| Hysteresis width | \(\Delta p_h=p_{\uparrow}-p_{\downarrow}\) for the same identified regime boundary | **Proposed measurement metric.** Requires upward and downward sweeps, standardized dwell/ramp, and repeat trials; no broad conventional-organ-pipe dataset found. |

### Negative results and counterevidence

- The cited dynamic-organ-pipe work explicitly sought stable pitch under changing pressure and achieved <±3 cents, yet its *timbre still changed substantially*: a 12–15 dB fundamental-amplitude rise and increasing spectral centroid. This demonstrates that pitch stability does not imply spectral stability, and that even engineered decoupling may trade pitch behavior for timbre behavior.
- The 2024 wooden-pipe pressure study varied both pressure and wall construction. It is therefore not a clean proof that every observed shift is caused by pressure alone; material and wall resonance must be controlled or modeled.
- First-pass claims that “pressure changes can shift pitch” are supported, but neither these sources nor the accessed studies establish a single monotonic pitch response for all flue pipes. “Higher pressure sharpens” is a practical tendency, not a universal assertion for all operating states.
- An increase in measured chest pressure is not proof of the same increase in flue-driving pressure. Pressure loss at the toe may be large and varies with toe/flue area ratio and flow.
- No source in this search supplied a multi-rank, matched geometry dataset giving pitch, every partial, broadband noise, both sweep directions, and measured pressure at the foot/languid. That absence blocks meaningful population averages and robust cross-rank normalized curves.

## Partials, spectral envelope and noise

### Partial amplitudes

Pressure modifies jet speed and the nonlinear waveform at the labium; the acoustic resonances then filter that drive. Thus partial amplitudes may change without a large fundamental shift. Near a mode transition, the response need not be a smooth spectral tilt: a partial can drop while another mode captures. INNOSOUND’s reported strong partial drops during unstable attack and the wooden-pipe pressure spectra in Danihelová et al. are evidence against “pressure = gain only.”

The open-tongue experiment is instructive but not directly transferable: it reports pressure-dependent centroid for a device whose coupled tongue/resonator dynamics differ from flue excitation. It also shows why measuring only fundamental level loses information. For conventional flues, the literature reviewed here establishes interaction qualitatively, but does not yield a reliable generic slope such as dB per mm H₂O for each harmonic.

### Noise

Flow noise is generated by foot/toe restriction, flue shear layers, turbulence, and edge/vortex interaction. The INNOSOUND report’s tendency for more restricted-foot voicing to generate more noise and for some open-foot configurations to lower noise at low pressure is configuration-specific, not a universal rule. Pressure should therefore index noise measurements independently from harmonic amplitudes. A noise floor measured in the room or microphone chain must not be mislabeled as pipe-generated wind noise.

An adequate dataset should retain a calibrated broadband spectrum and a time-aligned signal, since onset vortex bursts and steady turbulent noise are distinct. Report microphone location, bandwidth, background subtraction and whether levels are normalized to fundamental or absolute SPL.

## Onset regimes, ramp rate and hysteresis

Nolle–Finch and Mahu support treating pressure rise as a control trajectory. Fast opening can inject volume and produce a strong vortex impulse; slow rise can leave the jet initially missing the edge. Castellengo’s underblown/normal/overblown framing further warns that the transient may pass through regimes not present in the final steady note. In the practical rendering model, attack should therefore be conditioned on both final pressure and pressure history.

### Hysteresis: evidence boundary

Search surfaced the 2023 paper “Air Jet Dynamics in a Flue Instrument,” which states that regime changes can exhibit hysteresis: transition pressure depends on blowing history, and averaged jet profile changes abruptly at transition. This is evidence for flue-instrument regime hysteresis, but the accessible result did not establish that its apparatus is a representative organ pipe or provide a transferable pressure-width table. Do not claim a quantified hysteresis loop for conventional organ pipes from this result alone.

The older acoustic regime literature and Pykett’s critical-pressure account make hysteresis a plausible target for direct testing. Yet a single upward sweep cannot distinguish hysteresis from slow settling, pressure-control lag, thermal drift, or stochastic mode capture. A valid loop experiment must approach the same pressure from below and above, wait for documented steady-state criteria, repeat, and measure pressure at the pipe foot. Record the ramp rate because a dynamic transition threshold can depend on it even without true quasistatic hysteresis.

## Quantitative derivations allowed by current evidence

The only robust normalizations here are unit conversion and frequency-to-cents conversion; no cross-pipe normalized pressure response is justified.

* Danihelová pressure points: 588, 716, 814, 941 Pa correspond to 59.96, 73.01, 82.99, 95.85 mm H₂O (**derived**, divide by 9.80665). Rounded in the evidence table.
* Ideal jet-speed ratios across those points, if chest pressure were the entire flue pressure drop, would be \(\sqrt{p/p_{588}}\): 1.000, 1.103, 1.177, 1.265 (**derived, hypothetical**). Because pressure is reported at the windchest and toe/flue losses are unknown, these are not measured jet-speed ratios.
* A frequency shift should be reported as \(\Delta c=1200\log_2(f_2/f_1)\), not as Hz alone. Example only: a 1% rise is 17.23 cents (**derived**). This is a conversion, not a claim that a 1% pressure change causes a 1% frequency change.
* The 20–50-period attack interval in the open-tongue study is not a millisecond constant: for its three sound frequencies (about 278, 140, and 109 Hz), that implies roughly 72–180 ms, 143–357 ms, and 184–459 ms respectively (**derived**, period count × \(1/f\)). Because the paper gives “about 20–50 periods,” these are broad estimates and apply only to the non-flue experimental pipes.

## Implications for Schwellwerk

### Recommended representation (**proposed**)

1. Use local pipe-foot pressure (or a calibrated proxy) as the independent variable; keep chest pressure and foot pressure distinct in data and UI.
2. Store per-pipe/rank steady curves for cents, fundamental/RMS level, selected partial amplitudes, spectral centroid/tilt, and noise versus pressure. Store valid range and confidence; do not extrapolate past speech or mode-jump boundaries.
3. Represent stable regions with a monotone or shape-preserving interpolation only where measurements support monotonicity. Represent mode transitions explicitly as state boundaries or pressure-indexed layers; do not smooth a true jump into a generic continuous curve.
4. For dynamics, include pressure history, ramp rate and optional state-dependent thresholds. Enable hysteresis only when a repeatable up/down sweep demonstrates it; store separate upward/downward boundaries and dwell protocol.
5. For sample-based playback, use pressure-layer crossfades where available. Small within-regime pitch adjustment by resampling is a fallback, not a physical law; decouple transient and sustain playback so resampling does not distort attack timing. Pressure gain and spectral correction should be separately fitted.
6. Treat noise as a measured channel with pressure and onset dependence. Do not infer its level from harmonic spectral tilt.
7. Preserve evidence provenance: measured points, interpolation, theoretical priors and artistic overrides must remain distinguishable.

### Minimum measurement protocol (**proposed**)

For each representative pipe, record: exact pipe type (open/stopped/chimney), pitch, bore/shape, mouth width/cut-up, flue width/depth, toe dimensions, languid/lip geometry, nicking, pressure tap positions, air temperature, microphone positions, and wind-system configuration. Measure chest and foot pressure simultaneously; if possible measure jet velocity and flow.

Run repeated steady pressure steps spanning below speech threshold, normal operation and the highest safe stable state. Then run slow upward and downward sweeps with equal dwell times and at least one faster ramp. Synchronize pressure, audio and key/pallet command. Extract \(f_0\), partial levels, broadband noise, onset latency, mode identity and settling time with uncertainty. Repeat after warm-up and in randomized pressure order to expose drift. Keep absolute SPL and normalized spectra; both are needed.

Suggested minimum rank sample: bass, middle and treble pipes; at least one principal, wide flute, narrow string, stopped flute and chimney pipe; multiple voicing styles and toe/flue configurations. A single-pipe curve cannot be promoted to a rank law without held-out pipe validation.

## Search trail, citation chasing and gaps

Searches used combinations of *organ flue pipe pressure pitch*, *wind pressure cents*, *harmonics/spectrum pressure*, *overblowing*, *hysteresis*, *pressure rise time*, *windchest/foot pressure*, and *voicer report*. Citations were followed from the first-pass notes to Nolle–Finch, Mahu, Castellengo, Steenbrugge, the Danihelová wooden-pipe experiment, and the Rucz–Angster–Miklós dynamic-pipe papers. The 2026 Acta Acustica wind-network paper linked to the recent wind-supply literature, but it is principally pressure-network characterization rather than a pitch-response dataset.

Specific gaps:

* The Pykett plot’s numeric axes/data and apparatus were not recovered from the accessible text; no slope is quoted.
* Full-text extraction was incomplete for several paywalled or PDF-only sources. The 2004 wall-resonance result (reported maximum about 20 cents in first-pass research) needs direct verification before being used quantitatively.
* The 2023 flue-instrument hysteresis paper was found via search, but its apparatus, full methods and numeric loop width were not inspected. Its result is cited only as a lead and bounded claim.
* No quantified comparison across principals, flutes, strings, stopped and chimney pipes was found with identical pressure taps and sweep protocol.
* No source found so far provides measured conventional-flue noise-versus-pressure curves alongside partial amplitudes and pitch for a broad sample of pipe geometries.
* Historical voicer accounts overwhelmingly report operating pressures and practical responses rather than controlled pressure sweeps; they cannot establish universal pressure coefficients.

The absence of a universal coefficient is a substantive result, not a reason to fill the gap with an assumed linear mapping.

## Sources

1. Colin Pykett, “The physics of voicing organ flue pipes,” pressure/pitch discussion and Fig. 7 in “How the Flue Pipe Speaks.” https://www.colinpykett.org.uk/physics-of-voicing-organ-flue-pipes.htm ; http://www.colinpykett.org.uk/how_the_flue_pipe_speaks.htm
2. A. Nolle and T. Finch, “Starting transients of flue organ pipes in relation to pressure rise time,” *JASA* 91(4) (1992), 2190–2202. DOI: https://doi.org/10.1121/1.403653
3. W. E. A. Mahu et al., “Attack transient of a flue organ pipe,” *Topics in Applied Mechanics* (1993), 163–171. DOI: https://doi.org/10.1007/978-94-011-2090-6_17
4. M. Castellengo et al., “Acoustical Analysis of Initial Transients in Flute Like Instruments” (1999). https://www.lam.jussieu.fr/Membres/Castellengo/publications/1999a1-Flute%20transients%20Analysis.pdf
5. D. Steenbrugge, “Flow acoustical determinants of historic flue organ pipe voicing practices,” ISMA 2010. https://www.acoustics.asn.au/conference_proceedings/ICA2010/cdrom-ISMA2010/papers/p57.pdf
6. European Commission CORDIS, INNOSOUND final report summary (project 222104). https://cordis.europa.eu/project/id/222104/reporting
7. A. Danihelová et al., “Influence of Wood and Thickness of Back Wall of Wooden Organ Pipe and Air Pressure in Windchest on Sound,” *Applied Sciences* 14(17), 7897 (2024). https://www.mdpi.com/2076-3417/14/17/7897
8. P. Rucz, J. Angster and A. Miklós, “Examination of a novel organ pipe construction with blown open tongue,” DAGA 2016. https://publica.fraunhofer.de/documents/N-402340.html ; PDF: http://pub.dega-akustik.de/DAGA_2016/data/articles/000309.pdf
9. P. Rucz et al., “Experimental investigation of dynamic lingual organ pipes with blown open tongue,” DOI: https://doi.org/10.1121/10.0007227. Distinct from conventional flue-pipe evidence.
10. “Air Jet Dynamics in a Flue Instrument,” Euronoise 2023. https://dael.euracoustics.org/confs/fa2023/data/articles/000036.pdf
11. “Pitch and level changes in organ pipes due to wall resonances,” *Journal of Sound and Vibration* (2004). https://www.sciencedirect.com/science/article/pii/S0022460X03006436
12. First-pass context and complementary sources: `research/02-flue-pipe-physics.md`, `research/04-voicing-and-scaling.md`, and `research/06-wind-modeling.md` in the Schwellwerk research directory.
