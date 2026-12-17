# Pressure transients, jet formation, extinction, and restart in flue pipes

## Scope and headline result

This investigation extends and audits `research/deep-dives/flue-pressure.md` and
`research/deep-dives/extinction-restart.md`. The main advance is recovery and
page-level reading of a primary, experimentally grounded full text often cited
only as a qualitative account: M.-P. Verge, C. J. do Vries, J. J. de Vries, and
A. Hirschberg, “Jet formation and jet velocity fluctuations in a flue organ
pipe,” *JASA* 95(2), 1119–1132 (1994), DOI
[10.1121/1.408460](https://doi.org/10.1121/1.408460). Its flow visualization,
pressure records, apparatus dimensions, and dynamical equations show that a
flue-pipe attack is not just a delayed amplitude envelope: pressure-rise history
sets jet acceleration and trajectory, an initial volume-flow pulse precedes
labium impact, and the first impact triggers a sequence of vortex and acoustic
events.

The crucial boundary of the evidence is equally clear: this and the other
retrieved full texts are predominantly **attack / startup studies**. They do
not quantify a conventional organ pipe’s note-off extinction or repeated-note
restart as a function of closure pressure, inter-note gap, or prior mode state.
Attack physics explains why “release is the time reverse of attack” is
unjustified; it cannot supply the missing release/restart curves. The existing
Pykett release figures (tens of milliseconds and approaching a semitone for
some short pipes) remain author-reported measurements without the experimental
metadata needed to calibrate a general model.

Evidence labels used below: **measured** is an instrument observation reported
by a source; **model** is an equation or simulation; **derived** is arithmetic
from source values; **gap** means the source does not establish the claimed
quantity. Page references to Verge et al. give the journal’s printed page
numbers.

## Primary full-text evidence: Verge et al. (1994)

### Apparatus and what was actually controlled

The test article was a small, straight-flue, recorder-like brass pipe—not a
representative organ-rank survey. It was 283.0 mm long, open at the passive
termination, with 20.00 mm internal width, 5 mm walls, 75 mm foot length and
34 cm³ foot volume. The flue exit was 1.01 mm high; flue-channel length was
variable, with the model’s effective length calculated as 2.7 cm; the flue exit
to labium distance was 4.05 mm. The mouth area was 81 mm² and pipe cross-section
404.40 mm². These are unusually useful apparatus disclosures for interpreting
the transient, but also constrain transfer to organ pipes with different toe,
foot, languid, mouth, ears, and chest geometry (pp. 1120, 1125).

The authors compared a mechanically fast valve opening and manual slow
opening. Fast opening produced a characteristic foot-pressure rise time of
0.5 ms. The measured pressure overshot its eventual mean by about 25%, showed
oscillations near 1 kHz, and those oscillations damped within approximately
15 ms. The manual opening had a typical rise time around 10 ms. The pipe’s
round-trip acoustic wave time was about 2 ms. Thus the “fast” and “slow”
conditions straddled the acoustic travel-time scale; they are not merely
different attack-envelope durations (p. 1121, Figs. 2–3).

With steep pressure rise, an initial pressure pulse in the resonator was
observed, attributed to the initial acceleration / unsteady volume flow of the
jet. About 4 ms after valve opening, pressure peaks appeared; later peaks
repeated at intervals of about 2 ms, corresponding to the fundamental mode.
For steep rise, early oscillation could instead be dominated by the second or
third mode, followed by exponential growth, saturation, and transition toward
a lower mode. The pipe sustained its fundamental below 190 Pa, while above
270 Pa the second mode prevailed in the reported steady operating conditions
(p. 1121). The interval 190–270 Pa should not be misread as a measured universal
hysteresis width: it is not an up/down sweep of an identified boundary, and
the stated conditions are specific to this specimen.

The authors explicitly warn that their manually operated valve did not give
identical pressure histories trial to trial. Comparisons between fast and
manual opening are consequently strong qualitative evidence for rise-history
effects, not a clean replicated quantitative estimate of the isolated effect
of ramp time (p. 1120).

### The jet does not instantaneously acquire Bernoulli speed

The paper’s central dynamical model retains the inertia of the air slug in the
flue. With the paper’s notation, its Eq. (12) is:

\[
\rho_0\,l_e\,\frac{d v_j}{dt}
+ \frac{1}{2}\rho_0 v_j^2
= p_f-p_m ,
\]

where \(v_j\) is jet velocity at the flue exit, \(p_f\) is foot pressure,
\(p_m\) is mouth pressure, \(\rho_0\) is air density (adjusted for the
experimental gas conditions), and \(l_e\) is effective flue-channel length.
The first term is the acceleration/inertance term; only after it becomes small
does the steady Bernoulli balance \(v_j \simeq \sqrt{2(p_f-p_m)/\rho_0}\)
apply. For their geometry, integrating the nonuniform channel velocity gave
\(l_e=2.7\) cm (pp. 1124–1125, Eqs. 9–12). This is a concrete reason not to
derive transient jet speed from instantaneous chest pressure using a
memoryless square-root map.

The measured/modelled pressure response at the pipe entrance depended
dramatically on the foot-pressure rise time. During the first phase, transient
jet volume flux itself injects a pressure disturbance into the resonator; it
is not only the later periodic jet-edge feedback that excites sound (pp.
1121–1122, 1124–1125). A note-on model should therefore distinguish foot
pressure, mouth pressure, and jet velocity and retain at least a simple
flue-inertance state when the time scale warrants it.

### Initial volume flow, jet front, and impact

The authors model the initial acoustic signal as a response to the changing
volume flow entering the resonator. The model predicts an initial pressure
pulse; it does not model the entire later oscillatory attack with equal
accuracy. They state that a steep rise tends to direct more of the early jet
outwards, whereas a slow rise gives the jet time to deflect differently; for
their typical experimental rise times of 0.5–10 ms, the simple flow-split
model predicts much of the jet flow goes out through the mouth (p. 1126,
Eqs. 13–18).

For an upper bound on horizontal jet-front travel, they integrate the exit
velocity:

\[
X_{f,\max}(t)=\int_0^t v_j(\tau)\,d\tau
\tag{44, p. 1130}
\]

The paper compares measured front position with a uniform-jet upper bound,
small-time approximation, and a second-order panel/vortex method (Figs. 12–13,
pp. 1129–1130). The experimental curves with and without a labium overlap
before the front reaches it: within this experiment, the labium does not
control the jet-front position prior to impact (p. 1130). The visualization
and model also show why the front’s travel time alone is insufficient:
trajectory and deflection determine whether the sheet actually hits the
labium.

The abstract’s event sequence is unusually explicit (p. 1119):

1. Unsteady jet volume flow makes an initial acoustic signal **before** the
   forming jet reaches the labium.
2. The jet initially curves towards the exterior; under some conditions it
   initially misses the labium.
3. Labium impact is a crucial trigger for the transient.
4. Impact is followed by impulsive vortex shedding at the labium.
5. A high-frequency, varicose-like jet oscillation is seen; after about three
   periods of the pipe’s fundamental, turbulence appears and destroys the
   coherent structures.

That “about three periods” is reported for this specific experiment and
description, not a universal duration for organ-pipe chiff or for extinction.
The source also says pressure-rise steepness, moving the labium outward, and
ears around the mouth can increase the chance that the jet hits the labium
(p. 1119).

### Nonlinear losses and the meaning of mode capture

Verge et al. explain that the common linear-resonator / linear-jet-amplifier
model with saturation is incomplete: earlier theory overpredicted the
steady-state blowing threshold by approximately a factor of three and
fundamental amplitude by about an order of magnitude, in the comparisons
they cite (p. 1119). Their account assigns an important nonlinear role to
acoustically induced vortex shedding at the labium. For the fundamental of
their pipe, this loss was of the same order as radiation or
viscothermal damping (abstract, p. 1119; discussion pp. 1127–1129).

The implication for both notes under audit is specific: mode capture,
speech threshold, and loss of coherent jet structure should not be collapsed
into one smooth pressure-to-gain function. A tracked “pitch” during a transient
can switch between modes while the underlying acoustic spectrum contains
multiple mode components. However, this attack study does **not** measure how
that state evolves on pressure decay at note-off.

## Multisensor corroboration and its limits

Bordoni et al., “Sounding Mechanism of a Flue Organ Pipe—A Multi-Sensor
Measurement Approach,” *Sensors* 24(6), 1962 (2024), DOI
[10.3390/s24061962](https://doi.org/10.3390/s24061962), supplies open,
primary full text ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC10974865/)).
It studies a stopped wooden Bourdon pipe in an anechoic chamber with acoustic
vector sensing and 2,000-fps visualization, compared with a 3D LES model.
The actual pipe was 820 mm overall (80 mm foot, 740 mm resonator), 55 × 68 mm
internal resonator section, 18 mm mouth, and 0.5 mm windway depth (article
§3, Fig. 4). The simulation uses a 20 μs time step and stores fields every
50 ms; this output interval is much too coarse to resolve many sub-millisecond
jet events from stored field snapshots, even though internal integration is
finer (§3).

The measured first acoustic mode was 104.9 Hz versus simulated 102 Hz; the
first seven measured/simulated mode pairs and errors are tabulated in Table 2.
The intensity field was about 30% lower in the mouth center than at the sides
in this pipe (§5, Fig. 10). Crucially, the visualized real jet curved just
above the flue exit, while the simulation showed a straighter initial section;
the authors identify geometry imperfections and jet/acoustic interaction as
possible causes (§5, Fig. 11). This source strengthens the caution against
assuming a perfectly two-dimensional, fixed-shape jet. It is **not** a
pressure-ramp or note-off experiment: it does not provide extinction time,
restart thresholds, or quantitative hysteresis.

The PMC text’s introduction and methods give useful context, but its
measurements are an open-pipe-flow visualization and steady acoustic-field
comparison. Avoid presenting it as independent numerical evidence for a
release envelope.

## Audit of the two existing deep dives

### `research/deep-dives/flue-pressure.md`

* **Retain and sharpen the transient-history claim.** The 0.5 ms versus 10 ms
  rise-time comparison, 25% overshoot, approximately 15 ms damping, early
  pressure pulse, and mode progression are now directly traceable to Verge
  et al. (pp. 1121–1122). The existing note’s Nolle–Finch/Mahu summary is
  directionally consistent, but Verge provides a particularly inspectable
  equation-and-figure trail.
* **Add the flue inertance equation.** Equation (12), p. 1125, explicitly
  gives a first-order dynamical relation between pressure difference and jet
  velocity. This is more informative for transient simulation than a
  standalone \(U\propto\sqrt{\Delta p}\), which is only the steady limit.
* **Keep chest pressure separate from foot/mouth pressure.** The paper’s
  measured transient input is pressure in the pipe foot, with mouth pressure
  separately modeled/measured. Its results do not justify mapping chest gauge
  pressure directly to jet speed.
* **Qualify the mode boundary numbers.** Fundamental below 190 Pa and second
  mode above 270 Pa are for this one test pipe and its stated steady
  conditions (p. 1121). They are not a universal threshold pair, nor by
  themselves proof of hysteresis. Do not turn the 80 Pa interval into a
  loop width.
* **Turbulence-vortex sequence is useful but localized.** The ~three-period
  coherent-structure lifetime and vortex shedding are statements about this
  experimental system (p. 1119), not generic attack durations or steady
  spectra.
* **Keep the existing “no universal cents/pressure coefficient” result.**
  Verge’s paper is about startup pressure and flow, not a population of
  stable pitch-versus-pressure curves.

### `research/deep-dives/extinction-restart.md`

* **The evidence boundary should be made more explicit.** Verge and the 2024
  multisensor study illuminate formation and onset only. Neither tests a
  closed pallet followed by pressure drainage, nor repeated attacks at
  controlled gaps. They cannot validate a “hot reattack” state equation.
* **Retain the asymmetry warning.** The jet has inertia, nonlinear
  labium-triggered vortices, resonator mode state, and pressure-wave
  interactions. Reversing the startup pressure trace does not reverse these
  processes. Release and attack should therefore be measured separately.
* **Do not translate startup rise-time observations into note-off rates.**
  A 0.5 ms opening pressure rise or a 10 ms manual rise cannot be treated as
  a pallet-closing time or source extinction time.
* **Pykett’s release statements remain provisional quantitative anchors.**
  The accessible Pykett text reports residual groove pressure drainage on a
  tens-of-milliseconds scale and near-semitone pitch change before extinction
  for some pipes shorter than a foot, but does not supply pipe-by-pipe raw
  traces, calibrated pressure taps, sample size, or uncertainty. This search
  did not recover a primary dataset behind those figures. The phrasing in
  the existing note already appropriately limits generalization.
* **Do not call the 190–270 Pa onset/mode interval a note-off hysteresis
  result.** The experimental protocol is fast/slow opening and steady-state
  mode comparison, not a controlled ascending/descending extinction loop.

## Equations and measurable quantities worth carrying forward

1. **Jet acceleration / inertance** (Verge et al., Eq. 12, p. 1125):
   \[
   \rho_0 l_e \dot v_j+\tfrac12\rho_0v_j^2=p_f-p_m.
   \]
   \(l_e=2.7\) cm is the model’s effective channel length for their
   geometry—not a generic flue length.
2. **Steady jet limit** (same equation after the inertial term is negligible):
   \[
   v_j\simeq\sqrt{2(p_f-p_m)/\rho_0}.
   \]
   This cannot represent the initial pressure-rise interval without state.
3. **Front displacement upper bound** (Eq. 44, p. 1130):
   \[
   X_f(t)=\int_0^t v_j(\tau)\,d\tau.
   \]
   It predicts axial progress only; impact additionally depends on transverse
   deflection and mouth geometry.
4. **Pressure-history descriptors for a future experiment** (**proposed**):
   record foot pressure \(p_f(t)\), mouth pressure \(p_m(t)\), chest/groove
   pressure if accessible, jet velocity/flow, and source audio on a common
   clock. Derive ramp time to a stated fraction (e.g. 10–90%), overshoot
   relative to settled pressure, damped pressure oscillation frequency and
   decay, jet-impact time, first acoustic pulse, mode-energy trajectories,
   and extinction threshold. These variables are not interchangeable.

## What is still missing: extinction and restart evidence

No retrieved full text establishes any of the following for representative
conventional organ flues:

* a calibrated pressure-at-foot or groove-pressure decay curve after pallet
  closure, across pipe families and shared-groove loading;
* pitch, partial, or noise trajectories down through extinction, with repeat
  trials and identified mode state;
* measured closure aperture/time synchronized with pressure and audio;
* paired release/restart waveforms across note-off gaps, pressure, and
  registrations;
* a quantified up/down pressure loop distinguishing hysteresis from
  pressure-control lag, warm-up drift, or stochastic mode capture.

This is not evidence that such effects do not exist. It is an evidence gap:
available startup transients establish strong history dependence on attack;
they do not supply the inverse trajectory or a restart transfer function.

## Multilingual search and access audit

Searches included German `Orgelpfeife Abschalttransient Windlade Kanzelle
Druckabfall Tonhöhenänderung`, `Pfeifenorgel Repetition Ventil Schließzeit`,
French `tuyau d'orgue transitoire extinction pression vent soupape`, and
English equivalents for jet formation, pressure rise, pallet closure, and
restart. The multilingual query trail surfaced relevant French-language
organ-building material and German citations, but did not yield a
page-verifiable German or French primary research paper quantifying
conventional-flue extinction/restart. A discoverable German/English
educational or practitioner text is not substituted for missing experimental
data.

The 1994 JASA paper is accessible in full via the Eindhoven University of
Technology repository, despite its English text; its equations, measurements,
and journal pagination are directly inspectable. The 2024 Bordoni et al.
article is open full text in PMC. Searches also located the Springer
chapter “Attack transient of a flue organ pipe” (Mahu et al., 1993) and
Verge’s primary paper cites and discusses related startup work, but the
chapter was not independently extracted here; it is not necessary to the
claims above. No local Koenig archive materials were used or duplicated.

## References

1. M.-P. Verge, C. J. do Vries, J. J. de Vries, and A. Hirschberg, “Jet
   formation and jet velocity fluctuations in a flue organ pipe,” *Journal of
   the Acoustical Society of America* 95(2), 1119–1132 (1994).
   [DOI](https://doi.org/10.1121/1.408460);
   [full-text PDF at TU Eindhoven](https://pure.tue.nl/ws/files/113004341/1.408460.pdf).
   Page/figure/equation citations in this note refer to printed pages.
2. P. Bordoni, P. Odya, J. Kotus, and B. Kostek, “Sounding Mechanism of a
   Flue Organ Pipe—A Multi-Sensor Measurement Approach,” *Sensors* 24(6),
   1962 (2024). [DOI](https://doi.org/10.3390/s24061962);
   [full text](https://pmc.ncbi.nlm.nih.gov/articles/PMC10974865/).
3. W. E. A. Mahu et al., “Attack transient of a flue organ pipe,” in
   *Topics in Applied Mechanics* (1993), 163–171.
   [DOI](https://doi.org/10.1007/978-94-011-2090-6_17).
   Located as a citation/full-book PDF; not independently page-audited for
   this note.
4. The existing audit targets:
   [`flue-pressure.md`](flue-pressure.md) and
   [`extinction-restart.md`](extinction-restart.md).

## Local full-text working files

PDFs and extracted text used during this work are kept outside the findings
root in `findings/transients-work/`; there are no binaries in `findings/`.
The 2026 wind-system PDF endpoint returned HTTP 403 during download and was
not relied on here. Total downloaded material is below the 1 GB limit.
