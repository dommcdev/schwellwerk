# Wind-system evidence: primary-source deep dive

**Scope and status.** This note audits the first-pass claims in `research/05-wind-systems.md` and `research/06-wind-modeling.md`, follows the cited research into retrievable primary sources, and extracts evidence useful for model identification and validation. It distinguishes **measured** observations, **derived** calculations, and **proposed** tests. Page numbers below are the printed page numbers in the cited papers (not PDF viewer page counts); figure references are given where the evidence is graphical. This is an evidence note, not an attempt to treat different organ types, laboratory rigs, and models as interchangeable.

## Executive findings

1. The most useful newly verified primary source is Angster, Pitsch & Miklós, “Design of New Wind Systems for Pipe Organs” (ISMA 2007). It is the source behind the CRAFT statements, and gives the measurement arrangement, instrument locations, test method, qualitative comparisons and figure pointers. It does **not** publish the numerical ordinates or acquisition settings of its pressure traces in the paper text. The headline 28% / >50% values attributed to the DAGA 1999 paper are not independently recoverable from this paper.
2. The cited 2022 CFA work by Villegas Curulla & Fabre is now retrieved in full. It is a **single pipe / laboratory pressure-supply** experiment, not an organ wind-system experiment. The pipe dimensions, sensor positions, supply equipment, reservoir-volume comparison and model equations are specified. Figures 3–7 contain normalized or plotted pressure waveforms, but the authors do not tabulate time constants, fit errors, confidence intervals, or numerical pressure-step metrics. Its main implication is that upstream reservoir size and a pipe-foot volume can alter the pressure rise and the transient jet regime; it does not validate a multi-chest organ model.
3. The 2019 Fraunhofer review was retrieved in full. It explicitly warns that CRAFT project results were enterprise-owned and could not be published for several years; international workshops were used to disseminate methods. This explains why public reports provide less quantitative trace data than the first-pass note implies.
4. The “13.5 m trunk, 15 cm square, 8.6 L/s, 20% drop, 4 Hz” datum is attributed to Carlsson/Liljencrants in the first pass but Carlsson’s dissertation itself was **not** retrieved. It should remain a reported secondary-source benchmark, not be described as a directly inspected thesis result. The thesis record confirms the title, author and 2002 degree but its public landing page did not expose a downloadable full text in this retrieval.
5. No support was found in the retrieved primary sources for treating the first-pass numerical “28% typical / >50% faulty” as a universal range, or for promoting generic reservoir resonance formulas to an organ-independent validation target. These are scenario-specific observations/calculations, and the supplied sources omit the underlying traces needed to establish distributions.
6. The 2022 model paper describes an early physically based model but not a ready-made organ model: idealized foot flow, adiabatic gas in a small foot, turbulence assumption at the inlet, imposed/measured reservoir and mouth boundary histories, and no keyboard/pallet / shared-channel mechanism in the experiment. Its reported MATLAB runtime (under 400 ms per simulated second) is for that specific pipe model and hardware, not a scalable polyphonic benchmark.
7. Calibration is identifiable only when steady pressure-flow, reservoir displacement/pressure, and synchronized multi-location transients are measured together. A single output trace cannot distinguish trunk inertance, reservoir compliance, valve delay, pipe demand and sensor dynamics. Proposed tests below deliberately vary one physical factor at a time and reserve whole transients/topologies for validation.

## Search and retrieval record

### First-pass material inspected

- Read `research/05-wind-systems.md` in full (293 lines) and `research/06-wind-modeling.md` in full (204 lines). Their bibliography and inline uncertainties drove the retrieval targets.
- Primary downloads saved temporarily outside the repository under `/tmp/opencode/schwellwerk-research/`:
  - ISMA 2007: `fraunhofer.pdf`, converted to `fraunhofer.txt`.
  - CFA 2022: `cfa.pdf`, converted to `cfa.txt`.
  - ISMA 2019 review: `fraunhofer-review.pdf`, converted to `fraunhofer-review.txt`.
- Direct HTTP retrieval succeeded for:
  - `https://publica-rest.fraunhofer.de/server/api/core/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/content` (2007 paper).
  - `https://hal.science/hal-03848289v1/file/CFA2022_Comm286.pdf` (2022 paper).
  - `https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf` (2019 review).
- Carlsson record: `https://research.chalmers.se/en/publication/579` is cited by both first-pass notes. Tried a guessed `/publication/579/ file` URL (404; malformed space included) and found no direct full-text link by this attempt. The record/abstract is not equivalent to the dissertation. No full text is claimed here.
- Acta Acustica 2026 article linked in the first pass returned HTTP 403 at `https://acta-acustica.edpsciences.org/articles/aacus/full_html/2026/01/aacus260078/aacus260078.html`. No full text or underlying supplement obtained.
- Web-search tool calls failed at the service level for all queried titles (no search results returned). This is a tooling failure, not evidence that documents do not exist. Retrieval therefore followed URLs already cited by the first-pass notes, plus the bibliographies and references printed in retrieved papers. No claim of an exhaustive global catalogue is made.
- `ISMA 2019` text extraction covered the report’s opening and wind-research context. Its paper is a review of applied pipe-organ research, not a publication of the CRAFT wind time-series data.

### Priority unavailable sources / next retrieval targets

| Source | Current status | Why it matters / next avenue |
|---|---|---|
| Tobias Carlsson, *On Dynamic Behaviour of Wind Systems for Pipe Organs*, Chalmers doctoral thesis (2002), Chalmers record 579 | Full text unavailable in this pass; abstract/record only in first-pass notes | Core GOArt/Örgryte measurements and simulation. Query Chalmers repository by exact title/author; contact repository or author; check Swedish national thesis catalog and library holdings. Seek appendices for sensor positions, valve states, measured trace axes, errors. |
| Stephan Pitsch, *Entwicklung von neuartigen offenen Windsystemen für Kirchenorgeln*, Universität Siegen dissertation (2005) | Cited in ISMA 2007 references; dissertation not retrieved | Likely contains CRAFT raw methods, measured pressure traces, instruments, numerical test results and design software. Search Siegen university repository/catalog and German National Library (DNB) by exact title and author. |
| Angster, Pitsch & Miklós, DAGA 1999, “Einfluß von Winddruckänderungen auf den Klang von Orgelpfeifen” | Linked PDF in first-pass note; not retrieved in this pass | Needed to verify 28% and >50% and the actual pressure-to-sound experiment, pipe identity, pressure range, trace definitions and error. |
| Angster et al., DAGA 2000, “Untersuchung der Ursachen von instabilen Pfeifentönen bei Orgeln” | Search excerpt only in first-pass note; not retrieved | Source for cone-chest/register-channel 11 Hz “Zitterton”; inspect full paper and figure axes before treating 11 Hz as transferable. |
| Fraunhofer CRAFT report / IBP Mitteilung 444 (2004), Pitsch et al., “Einfluss neuartiger Windsysteme auf den Klang von Kirchenorgeln” | Identified in 2007 paper references; not retrieved | Likely comparative sound recordings and further measurements for open systems. Search Fraunhofer Publica by report number 444 and German title. |
| GOArt “An Analysis of the Zwolle Bellows” (van Eeken) and Davidsson, “The Wind Supply System and the Windchests” | Publication titles noted in first pass; no text retrieved | Needed to replace idealized wedge-angle calculations with actual bellows geometry and measurements; search GUPEA/GOArt and Swedish library catalogs. |
| Acta Acustica 2026 “From bellows to pipe foot…” | HTTP 403; not retrieved | Directly relevant new organ-scale experimental/lumped model; retry via DOI/Crossref, publisher API, authors’ repository or institutional repository. |
| German/Scandinavian dissertations beyond Carlsson/Pitsch | No additional full text located in this pass | Search DNB, Swedish Libris, GUPEA, Chalmers, University of Siegen repository, and institutional thesis repositories using German/Swedish terms: *Orgelwind*, *Windversorgung*, *Windsystem*, *Winddruck*, *orgelns vindförsörjning*, *orgelvind*. |

## Source A: Angster, Pitsch & Miklós, ISMA 2007

**Citation:** J. Angster, S. Pitsch, A. Miklós, “Design of New Wind Systems for Pipe Organs,” *Proceedings of ISMA 2007*. Retrieved PDF, 6 pages by extracted text. Public full text: [Fraunhofer Publica bitstream](https://publica-rest.fraunhofer.de/server/api/core/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/content).

### What was actually measured

The paper’s Introduction (printed p. 1) says twelve organ-building companies from nine European countries took part in a European Community CRAFT project. Instruments were selected to represent commonly used European wind-system designs, and measurements were performed on organs in Germany, France, Portugal, Spain, Belgium and Hungary.

- **Flow:** hot-wire anemometer at nine locations distributed over a wind-trunk cross-section between bellows and the tested division. The profile was used to estimate volume flow / consumption. Nine spatial points are not nine independent trunk stations; they sample the cross-section at one stated trunk location.
- **Pressure locations:** bellows, wind box (windchest/pallet-box region), and groove/tone-channel (“groove” in the text). This is more informative than a single regulator pressure: it permits separating bellows response from trunk/chest/channel drop, if synchronized traces and absolute axes are available.
- **Excitation:** pressure transients recorded while playing C-minor chords chosen for high consumption; pressure dependence on consumption was measured in bellows, wind box and groove.
- **Reported outcome:** significant pressure drops at every investigated system at high consumption; sudden changes of consumption produced transient oscillations; wedge-bellows systems were particularly susceptible. The paper attributes the results to Pitsch (2005).
- **Missing from this publication:** sampling frequency, sensor type/range, sensor calibration, acquisition filtering, exact organ names/configurations, exact chord voicing/registration, repeat count, uncertainty/error bars, flow values, and numerical trace ordinates. The figures are schematic/qualitative in the text version rather than a numerical dataset.

### Figures and claims

- **Figure 1, p. 1:** simplified traditional closed wind-system schematic. It supports architecture only, not any numerical parameter.
- **Figure 2, p. 2:** “Typical wind pressure transients with strong pressure oscillations (A) or large pressure drop (B).” No numerical scale is preserved in the text extraction and the figure should not be digitized as a quantitative trace without inspecting the original image at adequate resolution.
- **Figure 3, p. 2:** bellows outlet valve with feedback trunk.
- **Figure 4, p. 3:** bellows pressure in Falkenhagen, original arrangement (A) versus outlet valve (B). Authors report effective damping of existing oscillations and balancing of bellows drop. No numerical fit/error or precise static pressure given in text.
- **Figure 5, p. 3:** windchest outlet-valve mechanism (rotor, piston, spring, ceramic filter), with target pressure \(p_0\).
- **Figure 6, p. 4:** windchest pressure, original arrangement (A) versus outlet valve (B). Text reports good balancing and fast response due to low valve mass; no time constant/error metric in text.

### Design conclusions and limits

The authors characterize a traditional arrangement as a closed system: no outflow when no keys are played, mechanically regulated by a roller valve linked to bellows top plate. They explicitly say pressure drops and oscillations are intrinsic to closed systems and cannot be completely eliminated, but can be reduced by dimensioning bellows, trunks and valves (printed p. 2). This is a qualitative design conclusion, not a proof that all closed-system instability is audible or desirable.

They report bellows oscillations “usually” 3–10 Hz and practical long-trunk resonances mostly 10–20 Hz (printed p. 2). These should be read as the authors’ empirical/design ranges, not as precise modal estimates for every trunk. They say standard acoustic damping methods do not work effectively at those low frequencies and that open-system inflow/outflow provides effective damping.

The bellows outlet valve tested at Falkenhagen controls bellows pressure but cannot compensate losses between bellows and windchest; the authors consequently recommend short, straight trunks for that topology (printed p. 3). The windchest outlet valve tested at Plainveaux is said to respond quickly because of small mass. Open-system output was brighter because static wind pressure was higher; voicing should be adapted (printed p. 5). This is a confound in A/B sound comparisons: changed damping and changed working pressure occurred together.

The paper says a composed short musical test piece (“Valve Fantasy in C Minor,” Pitsch 2003) was played at different registrations and recorded. It reports improved damping as audible and the resulting sound as generally brighter due to higher static pressure (printed p. 5). No blinded listening study, participant count, level matching, or statistical result is reported here.

### Audit against first-pass notes

- “Twelve firms/nine countries,” six countries measured, hot-wire at nine cross-sectional positions, C-minor high-load chords, pressure measured at bellows/windbox/groove: **verified**, ISMA 2007 printed p. 1.
- “Wedge bellows especially susceptible,” pressure oscillations/drop in each tested system: **verified as qualitative author report**, p. 1. No per-organ numerical amplitude or distribution.
- “Open systems damp oscillation and balance drop”: **verified for the two described installations**, Falkenhagen and Plainveaux, pp. 3–4. Do not generalize to every open system or imply equal pressure at all points; bellows-outlet version explicitly does not correct trunk/chest losses.
- “Typical 28%; faulty >50%”: **not verified in this source**; the 2007 paper supplies no such numeric result. Keep tied to the 1999 DAGA source pending inspection.
- First-pass “a computer design tool … produced”: **verified only as simple design software for dimensioning closed systems** in p. 2; not enough detail to infer algorithm, validated domain or error.

## Source B: Villegas Curulla & Fabre, CFA 2022

**Citation:** G. Villegas Curulla and B. Fabre, “Incorporating the wind-chest reservoir and a foot model to the organ pipe time domain simulation,” 16ème Congrès Français d’Acoustique, Marseille, 2022, pp. 1–7. [HAL full text](https://hal.science/hal-03848289v1/file/CFA2022_Comm286.pdf).

### Experimental rig and conditions (printed pp. 2–3)

The authors explicitly separate their laboratory arrangement from a playable organ. Their model has a pressure supply feeding a reservoir and a single organ-pipe foot; the purpose is to examine the interaction of a reservoir and foot with and without resonator acoustic operation.

**Pipe dimensions, Table 1, p. 2 (mm):**

| \(L_p\) | \(R_p\) | \(R_{in}\) | \(H\) | \(W\) | \(h\) | \(W/h\) |
|---:|---:|---:|---:|---:|---:|---:|
| 422 | 25.9 | 3.7 | 39.4 | 9.72 | 0.72 | 13.5 |

Geometry is a conical foot of volume \(V_f\), inlet area \(S_{in}=\pi R_{in}^2\), and outlet area \(S_{out}=Hh\), leading into a window of area \(S_w=HW\). The 3.7 mm inlet radius is described as a fitted effective dimension because the real inlet contour is irregular.

**Pressure measurement locations, p. 2:** a pressure sensor at the reservoir outlet, a flush-mounted sensor in the pipe foot, and a flush-mounted sensor in the resonator 2 cm from the window. The paper’s Figure 1 depicts the reservoir/pipe geometry. These are pressure taps at three distinct physical locations; the resonator sensor is not a pipe-foot proxy.

**Supply and instrumentation, p. 2:**

- 4 bar supply through a Brooks Smart Flow 5851S valve, stated capacity 40 L/min.
- Valve PID settings \([K_p,K_i,K_d]=[1.1,12.0,0.0002]\), offset \(30\times10^3\), span \(12.5\times10^3\) (units not stated in the extracted paper).
- Atlas Copco LFx Super-Flow compressor; Endevco 136 DC amplifier; Endevco 8507 C-1/C-2 transducers; NI 9234 acquisition card.
- Steel wool in reservoir to attenuate noise.
- The paper does not state pressure-transducer calibration, uncertainty, sensor bandwidth, exact absolute pressure setpoint, or a complete acquisition anti-alias/filter chain in the extracted text.

### Equations and assumptions (printed pp. 3–4)

The model uses three coupled equations (Eq. 4, p. 3): inertial/Bernoulli inflow from reservoir to foot; foot compressibility/mass balance; inertial/Bernoulli outflow from foot to mouth. In simplified notation:

\[
\rho l_{in}\dot v_{in}+\tfrac12\rho v_{in}^2=P_{res}-P_{foot},
\quad
\dot P_{foot}=\frac{\rho_0c_0^2S_{in}}{V_{foot}}v_{in}
-\frac{\rho_0c_0^2S_{out}}{V_{foot}}v_{out},
\]
\[
\rho l_{out}\dot v_{out}+\tfrac12\rho v_{out}^2=P_{foot}-P_{mouth}.
\]

Assumptions include a perfect gas in adiabatic compressibility regime inside the foot, turbulence dissipating incoming kinetic energy, Kutta conditions at sharp edges, and an incompressible channel approximation because it is short relative to sound travel over the relevant pressure-rise transient. At the test condition, the authors report \(Re_{out}\) reaching 2250 transiently and settling to 1500–2000 in the first oscillating regime (p. 3). This is a regime-specific caveat; the paper does not establish that these assumptions hold for all organ foot geometries.

The discussion at p. 4 emphasizes that pressure-rise-time steepness depends on reservoir and foot volumes. It also separates equipment-induced behavior from the modeled organ behavior: the initial overshoot responds to PID tuning; subsequent oscillations reflect PID stabilization and reservoir-foot-pipe coupling. In a real organ, valve/pallet opening by the action is another contributor. These are important confounds when interpreting the trace as a pure organ response.

### Measurements, trace figures and validation limits

- **Figure 3, p. 4:** measured reservoir pressure over 500 ms after onset, 4 L and 20 L reservoirs, normalized by each condition’s steady-state pressure; additional cases block the resonator with foam. This is a *normalized* trace, not an absolute pressure comparison. The paper says same blowing conditions.
- **Figure 4, p. 4:** measured foot pressure, same 4 L / 20 L and resonator-blocked cases. The figure image is needed for digitized values; text provides no numeric rise-time or overshoot.
- **Figure 5, p. 5:** first 500 ms of pipe pressure for a 4 L reservoir; data offset for visualization. It is not directly comparable in absolute baseline to Figures 3–4.
- **Figure 6, p. 5:** spectra of reservoir, foot and pipe signals. Authors identify a disturbance around 100 Hz in reservoir and foot as responding to the compressor system. Resonator modal behavior dominates the spectra upstream. Do not mislabel that 100 Hz component as a wind-system resonance.
- **Figure 7, p. 5:** measured and simulated pipe-foot pressure during transient, sampled at 51.2 kHz. This high sampling rate supports their transient comparison; it does not imply a 51.2 kHz organ-network solver requirement.
- The text says the model’s measured reservoir and resonator data were used as initial/boundary conditions to isolate the problem. It calls this a “preliminary means of validation,” not an independent prediction from a fully modeled blower/reservoir.
- The nonlinear reservoir-foot simulation converged within tolerance \(10\times10^{-9}\) after three Newton–Raphson iterations per sample and took under 400 ms for 1 s simulated time in MATLAB on a 2.2 GHz processor with 16 GB RAM (p. 5). This is a computational report for the paper’s implementation and case, not an error measure or robust polyphony benchmark.
- At steady state, reported oscillating regime parameter \(\langle\theta\rangle=9.6\) (p. 5); the paper defines \(\theta\) in Eq. 2 as inverse Strouhal / reduced jet-velocity quantity. It is not a pressure time constant.
- No numerical rise time, 10–90% time, settling time, overshoot percentage, RMS/normalized error, parameter confidence interval, or held-out test is given in the retrieved article’s text. Figure 7 can be digitized, but should be marked as figure-derived data with pixel/digitization uncertainty.

### What it establishes—and does not

**Measured:** changing reservoir volume between 4 L and 20 L changes normalized reservoir/foot/pipe transient histories under the tested supply; pipe-foot transient differs when resonator operation is blocked; the reservoir/foot spectra include a supply-system feature near 100 Hz.

**Authors’ model result:** model captures a measured foot-pressure transient with plotted agreement in Figure 7 using measured upstream/downstream signals as inputs/initial conditions. The article does not report an error statistic, so “validated” should mean qualitative waveform comparison only.

**Not established:** a complete bellows/trunk/chest network; multiple simultaneous notes; key/pallet dynamics; a universal foot transfer function; a measured organ’s time constants; or that a given organ has 4 L / 20 L equivalent chest volumes. Their experimental rig uses a controlled laboratory valve and compressor, and PID behavior is visibly part of the response.

### Bibliography chase from the CFA paper

The references include Nolle and Finch on simultaneous multiple-pipe operation, Coltman on pressure mapping, Verge and collaborators on jet/window dynamics, Fabre/Hirschberg/Wijnands on labium vortex shedding, Segoufin et al. on window-region effects, and Angster/Miklós organ-pipe literature review. These are primarily **pipe excitation / aeroacoustic** references rather than evidence for organ-scale pressure distributions. A follow-up should retrieve the cited Nolle/Finch work because it is potentially relevant to how simultaneous pipes load a shared channel; do not use it as a substitute for Carlsson’s organ-network data.

## Source C: Angster, Rucz & Miklós, ISMA 2019 review

**Citation:** J. Angster, P. Rucz, A. Miklós, “25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart,” *ISMA 2019*. [Full PDF](https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf).

The review is useful principally for provenance and limits on public evidence. In its opening discussion (printed p. 2), the authors state that applicable results from applied research projects belong to the enterprises and could not be published for several years after project completion. Workshops for organ-building companies were the only international means of teaching research findings, design methods and software. This is consistent with the short 2007 public account and cautions against interpreting missing public trace tables as proof that no detailed measurements existed.

The paper’s substantial worked example is pipe scaling/chimney-pipe sound design, not wind-system transient calibration. It describes anechoic-chamber measurements and transfer-function work (printed pp. 2–3). It does **not** provide additional organ-wind pressure traces or numerical CRAFT validation errors in the inspected sections. Cite it for research-program context, not as numerical support for wind dynamics.

## GOArt, Carlsson, Örgryte and Cornell evidence audit

### Carlsson dissertation

The first-pass notes attribute to Carlsson (2002) a full-scale laboratory rig, numerical simulations, an Örgryte system with selectable layouts, speed-controlled blower success, trunk-length dependence, and a distinction between pallet-box pressure and tone-channel pressure under key touch. Those claims are plausible and trace to the Chalmers record/abstract and later summaries, but this pass did not retrieve the thesis. Hence:

- **Verified here:** thesis identity/title/date as cited by the Chalmers publication record; no more than bibliographic metadata.
- **Reported by first-pass source:** quoted findings and interpretation.
- **Not independently checked:** exact apparatus drawings, sensor locations and response, measured step traces, dimensions, test load, pressure scales, time constants, fit/validation errors, and page/figure numbers.

The quoted “13.5 m, 15 cm square, 8.6 L/s, about 20% initial loss, 4 Hz” case is cited in the first pass through Liljencrants’ essay, not a page-verified Carlsson thesis table here. Retain it as a **secondary-source reported test case**. Its 4 Hz is an observed oscillation in a coupled organ wind line, not simply the quarter-wave frequency of the 13.5 m trunk. A quarter-wave estimate would be a separate idealized calculation and cannot explain the observed mode without boundary conditions and network topology.

### Örgryte

The first-pass source reports 12 bellows of 4 ft × 8 ft, three interchangeable wind systems, five Sperrventile and a main shut-off valve. These topology facts can motivate a network graph, but are not themselves dynamic measurements. The critical evidence to obtain from Carlsson/GOArt would be the valve-state diagrams and same-load pressure traces across the alternative configurations. Without those, one cannot infer transfer functions or claim that any configuration is a preset quantitatively reproducible from dimensions alone.

### Cornell

The first-pass notes report multiple selectable historical systems, seven valves, approximately 80 ft of conductors, and pressure sensors in Rückpositiv, Hauptwerk, Pedal and bellows, with microphones. Treat this as an instrument-design and instrumentation report, not yet as a published calibrated dataset. No trace files, sensor specifications, sampling rates or pressure-versus-load curves were retrieved here. It would be a high-value validation venue: same instrument and pipework, switch topology, then repeat identical key sequence while recording each pressure tap and pipe audio.

## First-pass audit: numerical claims and modeling cautions

| First-pass claim | Audit result |
|---|---|
| 28% typical fluctuation and >50% in faulty systems | Not present in retrieved ISMA 2007 text. First pass cites Angster et al. DAGA 1999. Keep as source-specific until that paper and its figure/table are inspected; “typical” is especially unsafe without the sample count and definition of fluctuation. |
| CRAFT nine hot-wire points | Confirmed: nine points across one trunk cross-section, not nine points along a trunk (ISMA 2007 p. 1). |
| C-minor chord pressure transient | Confirmed as high-consumption excitation (p. 1), but chord voicing, duration, registration and repetition are not specified in this paper. |
| Pressure was measured at bellows, wind box and groove | Confirmed in 2007. Important distinction: these are different pressure domains; pressure at groove/tone channel can differ transiently from box pressure. |
| Bellows oscillations 3–10 Hz; trunk resonance 10–20 Hz | Confirmed as ranges stated by 2007 authors (p. 2), without individual-organ values or uncertainty. |
| Open outlet system eliminates oscillations | Overstatement if used generically. Authors report effective damping in two tests, but describe residual system design constraints; bellows outlet does not balance losses downstream to chest (p. 3). |
| CFA 2022 “reproduces steady pressures and transient rise times for all pipes” | Overstatement. CFA 2022 studies one laboratory pipe geometry. It compares a foot pressure waveform (Fig. 7) and uses measured boundary data; no all-pipes or organ-scale claim. |
| CFA 2022 quantitatively validates model | Qualitative plot agreement only in reported paper; no error statistic, parameter uncertainty, or independent held-out transient reported. |
| Taylor reservoir resonance 7.5–13 Hz | Not covered by newly retrieved papers. Keep as a formula-based or secondary-source estimate, not measured organ-specific validation. |
| 13.5 m trunk quarter-wave gives 6.3 Hz | This is a derived ideal boundary estimate, not a measured mode and not a contradiction of a coupled 4 Hz response. Must state assumed wave speed and termination condition. |
| A 1–4 kHz network update is adequate | A proposed engineering rate, not literature evidence. CFA’s 51.2 kHz is acquisition for pipe transient, while low-frequency organ pressure can be logged at lower rates. Choose solver rate from modeled poles / convergence and validate audio-rate interpolation separately. |
| “10% is practical no-robbing limit” | First pass cites Pykett, not independently verified here. This is an operational rule of thumb, not a universal perceptual threshold. |
| Universal ~0.08 cents/Pa pipe sensitivity | First pass combines particular pipe datasets. CFA 2022 does not validate it. Keep per-pipe/rank calibrated sensitivity and operating range; do not treat a single coefficient as a physical constant. |
| Wedge pressure \(p\propto\cos\theta\) | First pass labels this derived/unsure. None of the retrieved primary sources validates it; real linkage, fold and contact geometry remain unmeasured. |
| Reservoir/chest lumped network yields foot pressure | Physically motivated proposed model, but no cited source in this pass demonstrates identifiability from only one pressure signal. Sensor and topology measurements are required. |
| Hauptwerk reservoir parameters/equations | Not studied in retrieved primary research; manuals describe user-facing settings. Do not present guessed internals as validated physical equations. |

### Equation and units sanity checks worth preserving

- Use Pa and m³/s internally; 1 mm water column = 9.80665 Pa is a unit conversion, not an empirical result.
- Distinguish absolute pressure in gas-law equations from gauge pressure used for organ wind settings. Pressure differences in low-pressure flow equations are gauge-compatible; thermodynamic compressibility uses absolute pressure.
- In a network, a “pressure drop at maximum load” is not enough to identify flow law without measured flow. Fit steady \(\Delta p(q)\) and transient behavior separately.
- For the CFA foot equation, do not map its \(V_{foot}\) directly to organ chest volume: their foot is a small sealed conical cavity with an imposed supply and one outlet.
- Sensor transfer function, tubing, flush mounting, calibration and timestamp alignment can create apparent lag or attenuation. The CFA authors used flush-mounted foot/resonator sensors, but the 2007 public account does not disclose sensor details.

## Identifiability: what data can determine which parameters?

The first-pass network equations are useful hypotheses but parameters are not uniquely inferable from a single pressure trace. A practical sequence:

### 1. Static flow characterization

**Measure:** at fixed stable operating state, pressure at blower outlet, reservoir, chest and representative channel/foot, plus volumetric flow, at multiple flow loads and both increasing/decreasing load if hysteresis is possible.

**Identifies:** DC pressure-flow curves for trunk/valve/orifice losses (linear and quadratic terms over the measured range); regulator working point; gross cross-section restrictions.

**Does not identify:** inertance, compliance, moving mass, damping or delays. A static pressure drop alone cannot distinguish a narrow trunk from a restrictive valve without intermediate taps.

### 2. Reservoir mechanics

**Measure:** reservoir gauge pressure and lid displacement synchronously, including no-load rest, small imposed load steps, return/recovery, and multiple operating positions; record load mass/spring configuration and effective panel area.

**Identifies:** static pressure-versus-displacement/load relation; effective compliance; resonance frequency and damping if response is sufficiently excited and displacement is measured; possible end-stop nonlinearities.

**Confounds:** blower/controller dynamics and valve action. Either measure blower flow/valve position or use a controlled supply with independently characterized response. A pressure-only fit can trade off reservoir compliance against inlet valve gain/delay.

### 3. Trunk inertance and propagation

**Measure:** synchronized pressure on both sides of trunk and flow at one or more locations; apply a repeatable fast load step while holding regulator state as steady as practical. Repeat with changed trunk length/area or known added volume.

**Identifies:** low-frequency inertance from pressure difference versus \(dq/dt\), loss from steady \(\Delta p(q)\), and propagation/reflection delay if bandwidth and sensor synchronization resolve it.

**Confounds:** unknown load onset, sensor lag, compliant trunk walls and branching. Long-trunk “resonance frequency” alone does not identify a unique inertance/compliance pair.

### 4. Chest/channel / pallet

**Measure:** pressure on both sides of pallet, in pallet box and tone channel, key/pallet displacement or optical area-versus-time, pipe flow or calibrated load, synchronized key velocity/command. Include a blocked pipe/no-speech hydraulic dummy load.

**Identifies:** pallet conductance curve and actuation delay; shared-channel compliance and local pressure recovery; pressure coupling between pipes on the same note/channel.

**Confounds:** the actual pipe mouth is an active, nonlinear aeroacoustic load. A pipe-foot pressure waveform cannot by itself split pallet loss, foot inertance and mouth impedance.

### 5. Pipe foot and acoustic output

**Measure:** flush foot pressure (and ideally flow), upstream channel pressure, mouth/resonator pressure, synchronized audio, across several static pressure plateaus and pressure steps. Repeat for representative pipe constructions, pitches and voicings.

**Identifies:** foot transfer dynamics and rank/pipe response curves: cents/Pa, RMS gain, spectral envelope, latency/hysteresis and valid pressure range. CFA’s Figure 7 is a precedent for simultaneous foot and acoustic-system measurements, but its rig should not be mistaken for organ validation.

**Confounds:** temperature, tuning drift, microphone position/room, self-excitation regime transitions, and pressure-sensor loading. Separate intrinsic pipe response from room/microphone transfer.

### 6. Minimum viable model identification order

1. Calibrate pressure, flow and displacement sensors; characterize their bandwidth/delay.
2. Obtain static operating points and component \(\Delta p(q)\) curves.
3. Fit reservoir static compliance and mechanical response with measured displacement.
4. Fit trunk dynamics using pressure differences plus flow; only add distributed sections if propagation/reflection is observable.
5. Fit chest/channel and pallet dynamics with known actuation and load.
6. Fit pipe-foot / output mappings on isolated pipes.
7. Fit the assembled network to a training set; assess against held-out transient sequences and, preferably, held-out topology/registration conditions.

Report parameter confidence or practical identifiability (profile likelihood, bootstrap over repeated trials, or at least sensitivity/range tests). A good waveform fit alone is insufficient if many parameter combinations produce it.

## Proposed calibration and validation protocol

All tests below are **proposed**; they are not claims that the cited studies performed this exact standardized protocol.

### Instrumentation and common data format

- Pressure taps: blower-side source, reservoir plenum, reservoir outlet, trunk endpoints, chest/pallet box, one or more tone channels, representative pipe foot. For multiple divisions, include each chest and shared upstream trunk.
- Flow: calibrated flow meter or velocity profile across trunk. If using hot-wire traverse like CRAFT, preserve probe locations, profile and integration method.
- Mechanical: reservoir lid displacement; valve/pallet position when feasible.
- Audio: close microphone for pipe-level output and room microphone for perceptual/room effects; do not conflate them.
- Synchronization: common clock or measured timing offset; save raw, unfiltered sensor signals and documented anti-alias filtering.
- Metadata: static pressure in Pa and mm WC, temperature/humidity, organ topology, trunk dimensions and bends, reservoir type/travel/load, blower speed/control, stop registration, note events, key velocity, pipe identity, microphone/sensor models and calibration.
- Sampling: at least 1 kHz for slow supply dynamics is a reasonable **proposed minimum**; choose higher rate from sensor bandwidth and fastest modeled event. Preserve a separate high-rate acquisition for channel/foot acoustic transients. CFA’s 51.2 kHz is an experimental choice, not a required model-update rate.

### Test matrix

1. **Steady load curve:** no notes, then known sustained loads / measured airflow levels; derive \(\Delta p(q)\) by component.
2. **Single-note step:** same note and registration, controlled key attack/release; test bass, middle and treble, because the flow load differs. Repeat at least several times.
3. **Same-note registration step:** hold note, switch stops; isolates stop/slider and additional pipe load effects.
4. **Chord step:** repeatable C-minor load sequence, matching the CRAFT excitation in spirit; document notes, stops, onset duration and airflow. Record all pressure taps.
5. **Held-treble / bass-chord test:** hold a long treble note, apply repeated low-register chord bursts; track held-note pitch, level, spectrum and local pressure. This tests cross-load interaction and offers a musical output measure.
6. **Repeated-note train:** vary inter-onset interval and articulation, holding average load similar; distinguishes slow reservoir recovery from fast pallet/channel response.
7. **Topology perturbation:** on a switchable system such as Örgryte/Cornell, keep load sequence fixed and change only valve/trunk configuration. Fit one topology and predict another where practical.
8. **Reservoir perturbation:** vary known load, spring, travel or volume in a safe rig; test predicted resonance and damping rather than only refitting each condition.
9. **Open/closed regulation comparison:** match static working pressure and mean flow before comparing transient response; otherwise the brighter/higher-pressure confound reported in ISMA 2007 remains.
10. **Pipe pressure-response curve:** isolated pipes at plateaus across normal range, plus ascending and descending sequences and small steps. Measure cents, RMS, harmonic levels and speech transitions. Define when the pipe stops speaking or changes oscillation regime.

### Metrics to publish

For every event, publish absolute pressure traces and event times, with sensor location and units. Calculate:

- baseline pressure, minimum pressure and fractional sag;
- 10–90% pressure rise time, recovery/settling time (with settling band explicitly defined);
- overshoot and undershoot relative to final steady value;
- dominant damped oscillation frequency and decay constant, plus spectral confidence;
- spatial pressure differences and lag between tap pairs;
- flow peak, integrated volume drawn and steady \(\Delta p(q)\);
- repeatability bands and instrument uncertainty;
- model residual metrics (RMSE in Pa and normalized by steady pressure; peak error; rise-time/frequency error) on both fitted and held-out trials;
- pipe output: pitch in cents, RMS/level, harmonic ratios/spectral envelope, onset time and regime classification.

Do not publish only normalized pressure: normalization conceals differences in working pressure and absolute sag. Preserve both absolute and normalized views.

### Proposed acceptance tests for a Schwellwerk model

- **Static:** predict pressure at each instrumented node over measured load range within a predeclared tolerance based on sensor uncertainty (report Pa and %; tolerance should be established after data acquisition rather than chosen from literature).
- **Transient:** on held-out single-note and chord steps, match trough depth, rise/recovery time and dominant frequency; disclose residual waveforms, not just one scalar score.
- **Spatial:** reproduce ordering and delay of reservoir → chest → channel/foot signals; a scalar model cannot pass this test by matching only one tap.
- **Cross-load:** predict held treble output modulation when bass chord is added without refitting the held note.
- **Topology generalization:** use measured component geometry/valve state to predict an unseen configuration, at least qualitatively; this is a stronger test than fitting separate arbitrary “wind sag” coefficients.
- **Sound mapping:** use held-out pressure levels per rank/pipe, and test saturation/underblown transitions. Fit pitch and level separately from the pneumatic network.
- **Robustness:** vary integration step, network stiffness and event timing; publish convergence and CPU measurements on target hardware. Never count numerical oscillation as modeled bellows resonance.

## Backward and forward citation trail

### Backward leads surfaced by retrieved sources

- ISMA 2007 cites S. Pitsch (2005), *Entwicklung von neuartigen offenen Windsystemen für Kirchenorgeln*, Universität Siegen dissertation; Pitsch (2003), “Valve Fantasy in C Minor”; and Pitsch et al. (2004), IBP Mitteilung 444 on sound influence of new wind systems. These are the most direct backward targets for underlying CRAFT measurements.
- ISMA 2007 names partner firms and countries; the partners may retain organ-specific test records, software, or the “Valve Fantasy” recordings. The list includes Mühleisen, Wegscheider, Scheffler, Marcussen, Schumacher, Pels-d'Hondt, Ruffatti, Grenzing, Oficina e Escola de Organaria, Grassin, and Pécsi.
- CFA 2022 cites Nolle and Finch on shared-pipe/simultaneous operation, Coltman on pressure mapping, Verge and related work on jet/window behavior, and Angster/Miklós’ review. These support the *pipe/foot* branch, but not the 2002 GOArt network-level data.
- ISMA 2019 indicates enterprise ownership restricted publication of applied project data. Follow-up requests should ask for public teaching/workshop material, anonymized time-series, or permission rather than assuming an online report is missing accidentally.

### Forward leads requiring retrieval

- Search later publications by Carlsson and GOArt collaborators (Bergsten, Yokota, Davidsson, van Eeken) for citations to the 2002 thesis and Örgryte/Cornell sensor campaigns.
- Search citations to Pitsch (2005), IBP Mitteilung 444 and the 2007 ISMA paper for later reproductions of the pressure traces/design software. Use exact title variants in German and English.
- For the 2022 CFA paper, search later work by Villegas Curulla and Fabre and citations to HAL ID `hal-03848289`; seek supplementary data and the source for the measured boundary signals.
- For 2026 Acta Acustica paper, follow references and citations after the publisher becomes accessible; it may provide the first directly comparable multi-point organ pressure dataset. Treat its title/abstract-only first-pass description as provisional until methods and figures are inspected.

## Evidence labels for implementation work

- **Measured and source-verified here:** CRAFT sensor-placement concept and chord excitation; qualitative transient oscillations/drop in tested systems; comparative outlet-valve effects; CFA laboratory pipe dimensions, three pressure locations, reservoir-volume conditions, pressure traces and stated equipment; CFA authors’ identification of a 100 Hz supply-system disturbance.
- **Measured but only reported secondarily / not source-verified here:** 28% / >50% fluctuations; Carlsson 13.5 m trunk case; GOArt/Cornell system-specific instrument/sensor details; any uninspected trace-derived time constants.
- **Derived:** ideal resonance estimates from assumed dimensions and equations; digitization of figures; unit conversions; fitted values obtained from future data.
- **Proposed:** network structure, fitting sequence, instrumented protocol, metrics, held-out acceptance tests, model update rates and tolerances.

## References retrieved or prioritized

1. Angster, J., Pitsch, S. & Miklós, A. (2007). “Design of New Wind Systems for Pipe Organs.” ISMA 2007. [Fraunhofer Publica PDF](https://publica-rest.fraunhofer.de/server/api/core/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/content).
2. Villegas Curulla, G. & Fabre, B. (2022). “Incorporating the wind-chest reservoir and a foot model to the organ pipe time domain simulation.” CFA 2022, pp. 1–7. [HAL PDF](https://hal.science/hal-03848289v1/file/CFA2022_Comm286.pdf).
3. Angster, J., Rucz, P. & Miklós, A. (2019). “25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart.” ISMA 2019. [PDF](https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf).
4. Carlsson, T. (2002). *On Dynamic Behaviour of Wind Systems for Pipe Organs*. Chalmers University of Technology doctoral thesis. [Chalmers record](https://research.chalmers.se/en/publication/579). Full text not obtained in this pass.
5. Pitsch, S. (2005). *Entwicklung von neuartigen offenen Windsystemen für Kirchenorgeln*. Universität Siegen dissertation. Cited in reference 1; full text not obtained.
6. Pitsch, S., Schaupp, M., Angster, J. & Miklós, A. (2004). “Einfluss neuartiger Windsysteme auf den Klang von Kirchenorgeln.” IBP Mitteilung 444. Identified in reference 1; full text not obtained.
7. Angster, J., Pitsch, S. & Miklós, A. (1999). “Einfluß von Winddruckänderungen auf den Klang von Orgelpfeifen.” DAGA 1999. [PDF link in first-pass bibliography](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000732.pdf); not retrieved here.
8. Angster, J., Pitsch, S. & Miklós, A. (2000). “Untersuchung der Ursachen von instabilen Pfeifentönen bei Orgeln.” DAGA 2000. [PDF link in first-pass bibliography](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000074.pdf); not retrieved here.
9. “From bellows to pipe foot: experimental and lumped-parameter analysis of steady-state and transient pressure in a flue organ wind system.” *Acta Acustica* (2026). [Publisher page](https://acta-acustica.edpsciences.org/articles/aacus/full_html/2026/01/aacus260078/aacus260078.html); returned 403 in this pass.
10. Angster, J., Rucz, P., Miklós, A. (2017). “Acoustics of Organ Pipes and Future Trends in the Research.” *Acoustics Today*. [PDF](https://acousticstoday.org/wp-content/uploads/2021/08/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf).

