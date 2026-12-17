# Extinction and restart in organ pipes: release, repetition, and articulation

## Executive findings

1. A key release is not an instantaneous acoustic mute. In a bar-and-slider chest, pallet closure can trap pressurized air in the groove; that air continues to feed pipes while pressure drains through the pipes and restrictions. Pykett reports this interval as typically **tens of milliseconds**, varying with wind pressure, groove volume, stops/pipes, and pallet/chest configuration. The pipes’ pitch changes as pressure falls; his measurements suggest a change approaching **one semitone before extinction for flue pipes shorter than about one foot**. This is a useful existence proof and upper illustrative result, not a general distribution or a calibrated universal curve.
2. The source’s extinction and the room’s decay are categorically different processes. The former is powered residual pipe/chest flow and may have pitch/timbre evolution; the latter is the unforced decay of sound already launched into the room. A wet sample fuses them, which is why its release cannot be history-independent.
3. Rapid repetition has at least three independent gates: the action must close/reopen (mechanical repeat limit), groove/chest pressure must evacuate/recover (wind memory), and the pipe/resonator/room have not necessarily become silent (acoustic memory). Reattacking before full extinction is physically possible in fast actions, but it is not equivalent to starting from rest. Expect altered onset, residual tone, and interaction; do not implement a fixed “silence gap” as a universal physical law.
4. Key release rate can affect source termination on sufficiently responsive mechanical actions: slower pallet closure can prolong pressure decline and pitch droop. However, tracker flex, pluck, friction, pallet suction, and action geometry mean finger trajectory is not a direct, linear pallet aperture command. Woolley’s measurements emphasize timing/articulation as the ordinary player’s main expressive control, not continuous valve throttling.
5. Staccato is a musical duration/gap instruction, not a pipe’s release envelope. The audible articulation is the interaction of note-off timing, pipe extinction, next-note onset, room persistence, and registration. In reverberant rooms, a nominal key gap can coexist with substantial acoustic overlap.
6. Best Schwellwerk architecture: retain independent per-note source and room state; model or capture a pipe/chest release; allow overlapping release voices on retrigger; use a “hot reattack” path conditioned on elapsed-off time and residual source state; never reset the room on note-off/restrike. Keep algorithms parameterized and label empirical unknowns rather than inventing authoritative constants.

## Scope and audit of prior research

This deep dive audits `02-flue-pipe-physics.md`, `23-release-modeling.md`, and `37-touch-expression-midi.md`, then extends their release/retrigger coverage. It focuses on physical extinction and restart rather than general synthesis.

### Claims retained, narrowed, or rejected

| Earlier claim | Audit |
|---|---|
| Residual note-channel pressure drains in “tens of milliseconds.” (`23`, §§4, source [5]) | Retain as Pykett’s reported typical order of magnitude for the conventional slider-chest case. It is not a universal time constant. Dependence on groove volume, pressure, pallet, stops, pipe conductance, and chest topology is material. |
| Small flue pipes (<1 ft) can droop nearly a semitone before extinction. (`23`, §4; `37`, §1.2) | Retain with strict provenance: Pykett says “my measurements suggest.” The reviewed source does not provide a sample count, pipe dimensions, pressure values, raw traces, uncertainty, or a peer-reviewed table establishing a distribution. Do not market this as a typical measured value for every small pipe. |
| Mechanical release speed can prolong droop. (`37`, §§1.2, 1.4) | Physically plausible and asserted in Pykett; conditional on action responsiveness and control of closure. Not established as a routine expressive capability on all tracker organs. Woolley’s data cautions against treating key motion as a freely controlled pallet trajectory. |
| Pallet closure is around 30 ms. (`23`, §4, source [14]; `37`, Woolley claims) | This is a particular action measurement/description and must not be equated to acoustic extinction or used as a universal closure duration. The Woolley article/ISMA work cited in `37` includes an approximately 30 ms pallet opening transit in a specific instrument; that does not prove every release takes 30 ms. |
| A pressure spike after release can affect the next attack. (`37`, §1.3) | Retain as an observed wind-system coupling in the specific Woolley/GOArt context, but not as a universal “35%” coefficient. See the original organ/action context and measurement conditions before implementing a numerical impulse. The percentage in the prior note lacks a sufficiently detailed protocol in the cited popular article. |
| Release matching should correlate recent sustain against a release sample. (`23`, §§1, 7) | Retain as a useful *sample-seam* method, not a physical model of closure. Correlation cannot reconstruct a different groove pressure, pipe phase, room field, or attack history. |
| Short notes require short-note wet release samples / short-note room tails. (`23`, §3) | Distinguish source release from room state. For wet samples, age-specific releases approximate distinct captured histories. For dry source plus a persistent room convolution, short-note ambience should emerge from the current room state; do not scale or reset the room as though it belonged to an individual note. |
| Reattack needs a continuous “hot” transition. (`37`, §2.2) | A sensible testable proposal, not an established acoustic law. The available sources demonstrate transient sensitivity to supply-pressure history and action timing, but do not provide a validated universal reattack-state equation or thresholds. |
| Notes can simply be faded out over a short generic interval. | Reject as a physical claim. It can be a fallback or voice-budget policy, but must not be confused with pipe/chest extinction. |

### A caution about “the pipe release”

“Release” is used for at least four different things in this literature and in digital-organ code:

* **Key/action release:** finger motion, key return, tracker/pneumatic/electric action response.
* **Pallet closure:** valve motion and residual opening/conductance.
* **Source extinction:** pressure/flow and acoustic oscillation in the pipe cease or fall below audibility.
* **Recorded release tail:** source plus microphone, room response, other still-speaking pipes, and noise in a particular take.

Numbers belonging to one stage must not silently be assigned to another. In particular, a 30 ms pallet transit is not “a 30 ms pipe release,” and a seconds-long wet sample tail is not evidence that a pipe remains wind-driven for seconds.

## Physical chain from key-up to extinction

### 1. Action motion is a boundary condition, not the sound envelope

On a conventional slider chest, key motion operates a pallet below the note groove. Before closure, friction and linkage geometry can delay the valve’s movement; later, pressure forces may assist closure. Woolley’s mechanical-action observations, summarized in the cited ISMA paper and Diapason article, describe a pallet that starts closing after key release, then moves ahead of the returning key and seats before the key reaches rest (about 23% of key return travel remained in the reported example). The measured envelope did not begin to diminish until pallet closure. This is evidence against mapping MIDI note-off directly to a linear audio fade beginning at finger lift.

The behavior is not universal to all actions. Direct electric, electro-pneumatic, tubular-pneumatic, slider, unit, and individual valve systems have different delay, friction, travel, and local air volume. “Tracker action” itself covers materially different geometries, leverage, compliance, spring, pallet size, and wind pressure. Woolley’s result is a valuable measured case, not a universal action transfer function.

Pykett’s broader mechanical-action discussion treats release/repetition time as action-specific and analyzes repetition rate through key return and pallet closure. The exact rate depends on action construction, key/pallet masses, springs, friction, and travel. This means a musical maximum repetition rate should not be inferred from a pipe’s acoustic decay alone.

### 2. Groove pressure and residual flow

Pykett’s release-transient account describes a sounding pipe on a conventional bar-and-slider chest: pressure in the pallet box and groove are above atmosphere while the note is sounding. If the pallet closes rapidly, the groove remains charged; its pressure then declines as air leaves through the pipes and any restrictions. The duration depends on:

* groove volume and geometry;
* chest/pallet-box pressure and the pressure at closure;
* number and kind of pipes drawing from that groove (drawn stops / unitization);
* pipe foot, toe, flue and resonator conductance;
* pallet size, closure speed, leakage and any other restrictions;
* connected wind supply and its transient response.

Thus a note-specific release is coupled to chest/rank state. Even with the same pipe and same MIDI note duration, a different stop combination or concurrent note activity can produce a different pressure trajectory. The same groove can supply multiple pipes/stops; the source transient need not be independent by rank.

The 2026 Angster/Rucz/Miklós-related wind-system study cited in `37` is relevant to pressure evolution from bellows to pipe foot and reports a lumped model compared against measured steady pressures and transient rising times. Its abstract explicitly notes assumptions/limitations: homogeneous cavity pressure and a gap between effective and geometric parameters. It is primarily evidence that wind supply is a coupled dynamic system and that fitted model parameters are not automatically physical geometry; it is not, from the abstract alone, a universal validated note-off/repetition model. Read full paper tables/figures before adopting numerical parameter values.

### 3. Pitch and timbre during pressure fall

Flue-pipe oscillation depends on wind pressure; therefore, as residual pressure falls, frequency can shift before speech ceases. Pykett reports near-semitone pitch variation for small (<1 ft speaking-length) flue pipes at extinction. The physical direction is pressure-dependent (pipes generally go sharper with increased pressure; lower pressure tends to flatten), but an actual trajectory can be affected by the pipe’s pressure-frequency curve, operating point, voicing, transient modes, and loss of lock-in. A release may also change harmonic balance and noise as the jet weakens; a smooth pitch bend alone is not sufficient evidence of a complete physical model.

The evidence located here does not justify a global cents-per-millisecond droop, a single exponential pitch trajectory, or assigning the one-semitone endpoint to all high notes. Pipe family, speaking length, pressure, construction, tuning/voicing, and action/chest all matter. `02-flue-pipe-physics.md` already notes the lack of a universal cents/mm H₂O coefficient; the same caution applies more strongly during a non-steady release.

### 4. Acoustic resonator memory versus room memory

After supply flow falls, the pipe’s own acoustic field does not vanish at the same instant as the pallet closes. Its stored oscillatory energy decays according to resonator losses/radiation, while continuing flow can sustain or modify it during the pressure-drain phase. This is **source-side pipe ring-down**.

Sound emitted before and during that process has already propagated into the building. The room’s reverberant field continues after the pipe source becomes quiet. In a linear-room approximation, room output is a convolution of source radiation with an impulse response; it is a history-bearing state, not a per-note fade that can be cleared on MIDI note-off. The room may also be non-linear/time-varying in practice at high levels, but ordinary digital convolution assumes linear time invariance.

These mechanisms have very different scales: Pykett’s pipe/groove release account says typically tens of milliseconds; a reverberant church may retain audible energy for seconds (room RT is building/frequency dependent). This separation is consistent with `23` and `11-room-acoustics-reverb.md`. Do not interpret the long tail in a wet recording as prolonged wind or use a room RT as a source-release time.

### 5. Fast repetition and re-attack memory

At a rapid repeat the prior event may leave state in several places:

1. **Action state:** pallet has not seated, linkage/key is still returning, or the action cannot reopen yet.
2. **Groove/chest state:** pressure has not returned to its pre-note value; the next opening starts from a non-rest pressure field. Wind-system pressure waves from other notes can contribute.
3. **Pipe state:** the jet/resonator is still oscillating or in its release transient. Restart may reinforce, disturb, or recapture an oscillation rather than excite a quiescent pipe.
4. **Room state:** previous note’s reverberation persists, regardless of whether the pipe has stopped.
5. **Sampler state:** previous sample voice and release continue; new attack must not overwrite its tail.

The first four are physical/acoustic; the fifth is a digital implementation concern. They should not be collapsed into a single “time since last note” counter. A rapid re-strike can plausibly give a different attack or an apparently continuous tone. But the literature in these three files does **not** furnish a controlled dataset of reattack waveforms across pitch, chest, action, key-gap, and wind conditions. `37` cites GO’s `Pipe999MaxTimeSinceLastRelease` as an existing discrete sample-selection facility, not evidence of the real-world boundary or of a universal hot-restrike timbre.

Fast repetition is often discussed by organists as action repetition rate. That is a mechanical limit, distinct from whether sound in the room has decayed. A repeat may be mechanically possible while room overlap is extensive; conversely an action may not yet have reopened while the room is already quiet in a dry environment.

### 6. Staccato, note gaps, and articulation

For organ playing, duration and release timing shape articulation because there is no piano-like damper and no per-note hammer velocity. A detached/staccato phrase is formed by shortening key-down time and/or inserting gaps; the release is not a hard acoustic gate. Woolley’s study of organist performance emphasizes rhythmic timing, relative duration, and overlap as expressive means, and cautions that ordinary tracker mechanics limit the player’s ability to continuously control pallet speed after pluck.

The performance note `MUSICAL ARTICULATION IN THE ORGAN` (Finnish acoustics society proceedings; source below) explicitly frames timing as the subject: relative rest between tones (legato vs staccato) is one strategy, not the only possible dimension of articulation. This supports treating “staccato” as score/performance timing, not as a prescribed DSP envelope.

In a dry room, a short key gap can yield a perceptually clear gap if the source extinguishes rapidly. In a reverberant room, the old note’s tail may mask the next note’s onset even if the MIDI events are separated. In legato/repeated same-pitch contexts, source overlap can be especially ambiguous. The engine should preserve both the former release and the new attack and let their sum plus room state determine what is heard; articulation-specific shaping should be an optional, explicit policy, not an undocumented default.

## Quantitative evidence ledger (with confidence)

| Quantity / observation | Value and units | Geometry / method / provenance | What it supports; limits |
|---|---:|---|---|
| Groove residual pressure after pallet closes | Typically **tens of ms** | Pykett, “Physical Modelling in Digital Organs,” section “Release Transients”; conventional bar-and-slider chest described. Qualitative account, no tabulated test conditions in the page text reviewed. | Establishes finite, short source-side drainage; not a universal constant or measured statistical range. |
| Pitch change before extinction | Approaches **one semitone** in pipes **<1 ft speaking length** | Same Pykett section; author says “my measurements suggest.” No pipe dimensions, pressure, sample count, instrumentation, uncertainty or plot supplied in the accessible text. | Demonstrates potentially large endpoint shift; weak quantitative generalizability. |
| Mechanical pallet seating before key returns to rest | **17.8%** (1.6 mm of 9 mm dip) on model organ; ~3 ms ahead at Radley; ~23% in post-2006 summaries | Primary audit of Woolley (2006) PhD thesis ([woolley-2006-actions.md](../source-recovery/digital/woolley-2006-actions.md)): "23%" does not appear in the 2006 thesis (likely post-2006 ISMA 2010 / *Diapason* 2013); mechanism (suction snap + decay starts only at seating) is verified across model organ, Radley, and Ipswich. | Key position is not pallet position; not a universal release profile. |
| Pallet opening transit | **20–45 ms** post-pluck (typical ~30 ms) | Verified in Woolley (2006) pp. 100, 307 across model organ, Radley, and Ipswich. | Opening result only; do not repurpose as universal closure or pipe-decay time. |
| Groove closure pressure ringing vs. pallet-box spike | Groove undershoot **−2.1 to −3.6 mb** and **~200 Hz** rebound (+17% to **+34.7%** of 7.5 mb steady) over 35–40 ms | Primary audit of Woolley (2006) Figs. 6.26–6.34 ([woolley-2006-actions.md](../source-recovery/digital/woolley-2006-actions.md)): Woolley (2006) measured **single-groove** closure ringing, NOT pallet-box multi-note coupling (the "35%" claim in `37` conflated post-2006 pallet-box work with 2006 groove traces). | Keep single-groove acoustic ringing separate from pallet-box wind-chest surge. |
| Fast/slow action repeat time | Action-dependent; no defensible universal figure extracted | Pykett, “The Physics of Organ Actions,” models/compares action types and repetition rates; full page should be consulted for specific examples and assumptions. | Confirms action mechanics set a separate repetition ceiling; no one threshold for Schwellwerk. |
| Room tail | Seconds in many churches; varies by frequency/position | Room-acoustics literature, not a pipe-release measurement; see research file `11-room-acoustics-reverb.md`. | Supports separating room memory from tens-of-ms source release. |

**Units caveat:** the one-semitone figure is an interval, not a measured rate. “Tens of milliseconds” has no stated endpoints or uncertainty. The 23% figure is normalized travel, not time. These quantities cannot be combined into one envelope without new measurements.

## Testable release and retrigger algorithms

### A. Minimal physically structured source release

Maintain per-note source state `S = {p_groove, q_pipe, f_pipe, envelope/flow, action aperture, age, modulation}` and per-chest wind state. On key-up:

1. Schedule pallet closure from a configurable action model, rather than muting at event time. With binary MIDI and no action metadata, use a deterministic default profile; with continuous key position, estimate but do not assume exact pallet position.
2. Decay groove pressure toward ambient using a calibrated chest/pipe conductance model or measured per-rank/per-chest release curve. Do not use one global time constant unless the organ profile explicitly opts into approximation.
3. Drive source amplitude and pitch from pressure and pipe-specific calibration. Permit the oscillation/pipe state to ring down after flow has become negligible.
4. Feed this source into the persistent room bus. No per-note reset or room-tail scaling.

**Unknowns:** available literature gives no broadly representative parameter table for groove volume/conductance, per-pipe pressure-frequency curve near extinction, or room-coupled pipe ring-down. Treat model coefficients as measured/profile data or tunable hypotheses.

### B. Sampled release selection and seam matching

For wet sample sets, keep the existing `23` recommendation but make the semantics explicit:

* Select a duration class based on elapsed key-down time and attack maturity; use authored capture labels and a clear fallback.
* Match release variant by tremulant/modulation and other available state labels.
* Search only a bounded local region around authored release cue. Compare a short multichannel sustain history to candidate release windows; use correlation plus energy, spectral, stereo, and offset-prior penalties.
* Crossfade according to local correlation (complementary linear for highly correlated signals; constant-power/raised cosine as a candidate for weakly correlated signals), then preserve the old release voice independently.
* Mark these as **recording seam controls**, not physical pallet simulation. Wet release tails encode one room history and cannot perfectly fit arbitrary note history.

For dry samples, prefer compact source-side release data into a stateful room convolution. Do not add room convolution to already-wet tails without a deliberate de-wetting/separation workflow.

### C. Hot-restrike state machine (proposed, not literature-validated)

Track on each pipe/rank voice:

* `t_off`: time since prior pallet-close estimate (or note-off if unavailable);
* `r_source`: estimated residual source energy / release phase;
* `p_groove`: estimated groove pressure deviation;
* `q_pipe`: residual resonator state or a proxy (last waveform history);
* `t_attack`: current new-note age;
* independent old release voice and persistent room state.

At retrigger, classify by state, not one fixed time threshold:

* **Cold:** residual source and groove pressure below calibrated thresholds. Start normal attack.
* **Warm:** source or groove state remains. Start attack with reduced/modified transient or blend from old oscillation according to measured hot-restrike captures / model.
* **Overlapping:** former note remains appreciable. Preserve its release voice and launch new attack as a distinct event. Same-pitch phase interaction is allowed; do not force phase continuity if the physical event would not guarantee it.

Use a smooth transition in *features* (e.g., residual energy and pressure), not a hard `MaxTimeSinceLastRelease` boundary. For samples, use authored hot-restrike captures where available; otherwise fall back to normal attack with conservative crossfade and label reduced physical fidelity.

### D. Evaluation protocol

Create a reproducible capture set before assigning production constants:

1. Select representative open/stopped flues (treble, mid, bass), at least one reed, and multiple chest types if available. Record pipe geometry/scale, pressure, stops sharing groove, pallet/action, microphone position, room condition.
2. Capture (a) steady sustain, (b) rapid and slow note-off, (c) repeated same pitch at a sweep of off-to-on gaps, (d) neighboring notes released/restruck on shared chest, (e) varied stop loads. Record key, pallet if accessible, groove/foot pressure, and audio synchronously.
3. Measure source-side pitch trajectory, spectral centroid/bands, amplitude, noise, extinction threshold, and onset after retrigger. Separately measure/estimate room impulse response or record sufficiently dry/close source.
4. Sweep repeat gap densely around the observed action closure and acoustic extinction—not preselected milliseconds—and repeat across wind pressure and registrations.
5. Compare listening tests among (i) hard mute, (ii) generic fade, (iii) release sample, (iv) hot-state model, and (v) measured/captured hot-restrike variants. Blind-test articulation intelligibility, click/gulp, pitch-tail plausibility, and perceived repetition.
6. Test room separately: identical dry-source events into a persistent convolution versus wet note samples. Verify that note-off never truncates prior room energy and that short notes inject less total room energy naturally.

**Metrics:** note-off waveform discontinuity; source energy vs time; instantaneous pitch confidence and cents; integrated energy after key-up in source and room buses separately; onset time/spectrum on reattack; peak overshoot and cancellation; same-pitch beating; articulation/gap perception; room-tail continuity.

## Implementation recommendations for Schwellwerk

1. Give action, chest/pipe source, and room distinct state ownership and timescales.
2. Model note-off as a state transition, not `voice.stop()`. The former source releases; the room continues.
3. Keep old release and new reattack as separate event voices, even for the same MIDI key.
4. Provide profile-specific measured or authored release metadata: action type, note/chest grouping, pipe family/pitch, wind pressure, duration class, dry/wet/perspective, and confidence.
5. Do not infer pipe closure timing from Note-Off velocity alone. If continuous key motion exists, treat it as an input to an action model with calibration; if not, use a stable default.
6. Include a fast-repetition compatibility mode for imported sample sets, but expose it as a sample-selection behavior. Do not describe its threshold as a physical pipe-rest time.
7. Make any “articulation boost,” tail truncation, or retrigger de-click DSP an explicit rendering policy separate from the physical source model.
8. Ensure tail voice stealing is energy-aware and smooth; room state should remain even if a source/release voice is budget-truncated.
9. Instrument and log these state transitions offline; avoid locks/allocations/unbounded sample searches in the audio callback.
10. Do not implement a global semitone droop or a fixed tens-of-ms fade based solely on the cited qualitative measurement.

## Gaps and source quality

* **Most important missing primary data:** Pykett’s release section gives qualitative method/result but no inspectable pipe-by-pipe table or test apparatus details in the accessible article. Locate the underlying article/measurements or contact author before deriving a calibrated curve.
* **Woolley thesis:** the citations in `37` point to a full Edinburgh PhD thesis and related conference/article outputs. The accessible summaries are useful but not a substitute for extracting exact experimental setup, sample sizes, axes, calibration, and figure/page references from the thesis PDF. The 23% and 30 ms claims need thesis/page/figure verification before design specifications.
* **Wind model:** the 2026 Acta Acustica paper is primary and unusually relevant, but its abstract alone does not establish release/restrike validation. Full-text extraction of equations, setup, geometry, measured pressure traces, fitted parameters, and whether note-off was tested remains necessary.
* **Repetition corpus:** no systematic open dataset was found in the reviewed material for paired release/restrike waveforms versus inter-note gap and chest loading.
* **Pipe-family coverage:** the strongest numeric release report concerns small flues. No equivalent measured droop table was located for reeds, stopped flues, large bass pipes, unit chests, or differing actions.
* **Historical acoustics:** sources establish the importance of historically informed articulation and action feel, but no single historical staccato duration applies across repertoire, instrument, room, and tempo. Performance-practice claims should not be converted into signal-processing constants.
* **Bilingual/multilingual coverage:** relevant German terms include *Ansprache* (speech/onset), *Abstrakt* (tracker), *Pfeifenwerk* (pipework), *Windlade* (windchest), *Kanzelle* (groove/channel), *Spielventil/Pallet* (note valve), *Abstoß/Abklingen* (decay), *Repetition* (repetition). French *attaque*, *extinction*, *articulation*, *sommiers* (windchests) are useful search terms. This pass did not independently verify additional German/French primary full texts; translations/search snippets should not be cited as primary evidence.

## Sources and citation trails

### Primary / near-primary sources inspected or cited

1. Colin Pykett, “Physical Modelling in Digital Organs,” 2009, revised 2012, section “Release Transients.” Full text: https://colinpykett.org.uk/physmod.htm . The key statements are the charged groove after rapid pallet closure, finite drainage, dependencies, tens-of-ms typical interval, and near-semitone measurement for <1 ft flues. Author-engineer article, not a controlled peer-reviewed dataset.
2. Alan G. Woolley, “Control,” Proceedings of ISMA 2010, PDF: https://www.acoustics.asn.au/conference_proceedings/ICA2010/cdrom-ISMA2010/papers/p2.pdf . Specific mechanical-action key/pallet/groove observations and performance-timing work.
3. Alan G. Woolley, “The Organ: A Dangerously Inexpressive Musical Instrument?”, *The Diapason*, Oct. 2013: https://www.thediapason.com/content/organ-dangerously-inexpressive-musical-instrument . Accessible summary of action observations; secondary to the thesis/experimental work.
4. Alan G. Woolley, *The Physical Characteristics of Mechanical Pipe Organ Actions and how they Affect Musical Performance*, PhD thesis, University of Edinburgh (2006): https://www.acoustics.ed.ac.uk/wp-content/uploads/Theses/Woolley_Alan__PhDThesis_UniversityOfEdinburgh_2006.pdf . Full thesis should be checked for figures/pages and measurement protocol.
5. Colin Pykett, “The Physics of Organ Actions,” full article: http://www.colinpykett.org.uk/the_physics_of_organ_actions.htm . Forward trail from physical-action/repetition claims; distinguishes action repetition rate and release-time definitions. Full numerical examples require extraction from the relevant tables.
6. Gonzalo Villegas et al., “From bellows to pipe foot: experimental and lumped-parameter analysis of steady-state and transient pressure in a flue organ wind system,” *Acta Acustica* (2026): https://acta-acustica.edpsciences.org/articles/aacus/full_html/2026/01/aacus260078/aacus260078.html ; PDF https://acta-acustica.edpsciences.org/articles/aacus/pdf/2026/01/aacus260078.pdf . Primary wind-system study; see explicit model limitations.
7. Nolle, A. W. & Finch, T. L. (1992), “Starting transients of flue organ pipes in relation to pressure rise time,” *JASA* 91(4), 2190–2202. DOI https://doi.org/10.1121/1.403653 . Attack-focused, but useful forward trail to pressure rise/chest transients; it does not itself establish note-off release constants.
8. Nick Appleton, “Release alignment in sampled pipe organs – part 1” (2014): https://appletonaudio.com/blog/2014/release-alignment-in-sampled-pipe-organs-part-1 . Digital seam/correlation method; not physical extinction.
9. Colin Pykett, “Wet or Dry Sampling for Digital Organs?”: https://colinpykett.org.uk/wetdry.htm . Wet-release/room-history issue; author’s technical discussion, not a controlled room study.
10. C. B. Fisk, “Articulateness and the Organ: A problem for the Organ Builder”: https://cbfisk.com/writing/articulateness-and-the-organ-a-problem-for-the-organ-builder/ . Builder’s historically informed discussion of speech/chiff and the effect of voicing/nicking on articulation; qualitative craft source, not acoustic measurement.
11. “Musical Articulation in the Organ,” Finnish acoustics society proceedings PDF: https://www.akustinenseura.fi/wp-content/uploads/2013/08/o06.pdf . Performance/timing framing of organ articulation; complements but does not quantify pipe extinction.

### Citation-trail map

* Pykett release source → his “Physics of Organ Actions” for action return/repetition mechanics; his pipe-physics pages for pressure-frequency behavior. Need follow Pykett’s numbered bibliography and retrieve any underlying original experiments.
* Woolley ISMA/Diapason summaries → 2006 Edinburgh PhD thesis → related GOArt and Eastman experiments. The thesis is the critical primary full-text follow-up for apparatus and figure-level verification.
* Angster/Rucz/Miklós 2017 *Acoustics Today* review → Visser’s wind-system model and studies of pallet-valve pressure drops/groove pressure waves → 2026 Acta Acustica experimental/model paper. Search its bibliography for the primary pressure-wave and organ-action measurements; distinguish attack from closure/restart.
* Nolle & Finch (1992) and Fletcher transient papers → onset-pressure response and mode capture, not a direct release model. Use these only as mechanistic analogies, not proof that attack and release are time reverses.
* Appleton / Pykett wet-dry / GrandOrgue release code → engineering strategies for prerecorded tails and seams, not evidence about real pipe/chest time constants.

## Search log / remaining searches

Searches run in this pass included English terms around organ pipe release transient, pallet closing, pitch droop, residual pressure, rapid repetition, reattack, staccato, and musical articulation. Results surfaced the core Pykett/Woolley sources and the 2026 wind-system paper. Secondary snippets were not treated as measurements.

Recommended next searches for the next research wave:

* German: `Orgelpfeife Abschalttransient Windlade Kanzelle Druckabfall Tonhöhenänderung`, `Pfeifenorgel Repetition Ventil Schließzeit Windkanal`, `mechanische Traktur Repetitionszeit Messung`.
* French: `tuyau d'orgue transitoire extinction pression vent soupape`, `sommiers orgue pression fermeture note répétition`.
* Thesis repositories: Edinburgh/Woolley figure and appendix search; TU Budapest/GOArt dissertations on action, groove pressure, pipe speech and wind system.
* Historical sources: organ builders’ descriptions of *articulateness*, pallet closing, repetition, *Spielart* and note repetition; treat historical prescriptions as playing practice, not physical measurements.
* Forward citations from Pykett’s release statement and Woolley thesis; backward references in the 2026 Acta paper for pressure-wave measurements.

