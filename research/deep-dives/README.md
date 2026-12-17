# Evidence checks and follow-up experiments

The most consequential question is whether the data support a particular
*behavior*, not whether an equation can generate it. Use these notes alongside
the [first survey](../README.md). Where they conflict, follow the cited
experiment, source revision or dataset record and check its scope.

## What changes the design?

Two starting points: [Koenig's measured wind and key data](koenig/README.md)
for the modern experimental record, and [historical builders](historical-builders.md)
for what period instruments were intended to do.

### Follow-up primary sources and measurements

- [Scandinavian wind systems and DAGA 1999](carlsson.md): the recovered paper
  reports maximum fluctuations, not a typical percentage to use for every organ.
- [Jet formation, onset and extinction](transients.md): where the evidence
  supports separate attack and shutdown models.
- [Conference proceedings and theses](proceedings.md): alternatives to
  replaying a fixed sustain.
- [St. Jakobus room measurements](acoustics.md): analysis of 108 responses,
  with code, derived results and corrected dataset rights. The 20 dB decay
  interval is distinct from the extrapolated reverberation time.

| Decision | Evidence and limits |
| --- | --- |
| Which wind parameters can we fit? | [Wind evidence](wind-evidence.md) separates instrument tests from lab supply experiments. A pressure drop measured on one trunk is not a preset for every organ. [Dataset verification](dataset-verification.md) identifies simultaneous pressure, key and sound measurements. |
| How should a pressure change sound? | Fit [flues](flue-pressure.md) and [reeds](reed-response.md) separately. A slope at one operating point does not characterize the onset or overblowing threshold. |
| Should near-unison pipes lock? | [Coupling evidence](coupling-evidence.md) supports locking in particular experiments but not a global correction for beating. Use uncoupled playback as the control. |
| Should a repeated key replay the same attack? | [Extinction and restart](extinction-restart.md) distinguishes residual oscillation from the previous note's reverberation. Compare short gaps against fully rested attacks. |
| How does expression reach the listener? | [Tremulant dynamics](tremulant-dynamics.md), [enclosure measurements](enclosure-measurements.md) and [spatial capture](spatial-capture.md) identify what to measure at the source and what to measure in the room. |
| What is one voice? | [Console semantics](console-semantics.md) gives event sequences for testing shared valves, stops and couplers. [Friesach survey](friesach-survey.md) separates physical files, ODF references and sampled estimates. |
| What do existing engines actually do? | [GrandOrgue source verification](grandorgue-verification.md) and its [pitch probe](go-checks/pitch_increment.py) distinguish pitch step from actual error. [Hauptwerk evidence](hauptwerk-evidence.md) distinguishes documented workflows from implementation guesses. |
| Which alternatives deserve a prototype? | [Synthesis lineage](synthesis-lineage.md), [GPU physical modeling](gpu-modeling.md) and [listening evidence](listening-evidence.md) separate engineering feasibility, audible difference, preference and resemblance to the instrument. |

## Three checks to run before trusting an improvement

1. **Check the denominator.** The Friesach header census covers 12,148 WAVs;
   pitch analysis covers 220 selected files. A mixture's strongest peak need
   not identify a single physical pipe. Look at [the tables and code](friesach/).
2. **Check the reference.** A console microphone and a nave microphone hear
   different balances. Compare corresponding positions and preserve timing
   across channels. Distinguish the pressure probe in the foot from the one
   near the mouth.
3. **Check the null result.** Retain cases where a simpler renderer wins or
   listeners cannot distinguish a change. An inconclusive small listening
   panel is not proof of equivalence. Keep implementation cost in the record.
