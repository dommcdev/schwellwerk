# The held pipe: a first experiment for Schwellwerk

Hold a quiet Principal 8′. Add a large chord on another manual. Release the
chord without lifting the original finger. Listen to the note that never
stopped. **Can you tell from that one pipe what happened elsewhere in the organ?**

This is a proposed experiment, not a measurement. It tests whether modeling
shared wind adds audible information that isolated pipe recordings lack. A
well-regulated organ may show very little change. Reproducing that result
would be just as important as reproducing a conspicuous sag.

## Why start here?

A sampler can reproduce one recorded note spectacularly and still give a
wrong answer to this question. A global pitch wobble can give an equally
wrong answer in the opposite direction: two divisions may have independent
regulators. A slider chest adds another distinction: drawing a stop under
a held key adds demand downstream of an already-open pallet. Playing an
adjacent key opens a second pallet. The same number of speaking pipes need
not produce the same pressure history.

Read [wind modeling](06-wind-modeling.md) alongside [chest and action
measurements](07-windchests-and-actions.md). Start with the physical routing
of one instrument. Treat unknown connections as unknown. Never infer supply
topology from the stereo panorama or a MIDI channel.

## Make the hypotheses disagree

| Trial | Change while the probe note sounds | What it separates |
| --- | --- | --- |
| A | Nothing; repeat on different takes | Drift, beating and estimator noise |
| B | Add and remove neighbors on the same chest | Shared supply response |
| C | Draw a second rank on the held key | Additional same-channel restriction on a slider chest |
| D | Load another chest sharing a reservoir | Upstream coupling versus local restriction |
| E | Load a demonstrably independent supply | Acoustic spill and false global modulation |
| F | Request the same physical pipe through a coupler, then release one route | Action bookkeeping: no duplicate attack, air demand or premature release |

Choose trials the actual instrument permits. For F, confirm the action
really combines both routes at one valve. Match **flow**, if measured,
rather than counting keys when comparing B–D. Vary the length of the load
and the gap before reloading. Randomize trial order and repeat A throughout.
Save a synchronized event log, registration, temperatures, microphone
positions and, where an organ builder can instrument them, pallet-box and
probe-foot gauge pressure. Keep an unprocessed room pair for listening.

Choose a probe whose partials avoid the added chord. Track several isolated
partials near the probe with complex demodulation; unwrap phase only above
a confidence threshold. Convert partial frequency to estimated fundamental
by dividing by harmonic number; compare estimates before aggregating.
Disagreement, especially when the chord enters, can indicate leakage or
beating. Record the analysis bandwidth, delay and time resolution. A long
pitch window that erases a brief sag cannot disprove it. Never equate a
microphone level dip with a pressure drop.

## Smallest useful renderer

1. Render an unchanged recording with its original loop, release and
   microphone relationships. Save this as the null condition.
2. Replay a **measured** pressure trace into the probe renderer. Fit pitch,
   level and spectral response separately. This tests the sound mapping
   before judging the pneumatic solver.
3. Replace the trace with a shared regulator and chest model. Then add a
   single tone channel. Keep these versions switchable and replay identical
   timestamped events through each.
4. Hold back at least one registration and one load duration for prediction.
   Compare onset lag, signed peak excursion, recovery and oscillation period
   against the spread of repeat takes. A model that fits one chord and fails
   the next may be fitting the room or the registration.

Use **deviation from the recording condition**, not deviation from an ideal
organ. If the original sample captures its own startup pressure transient,
subtract the modeled solo trajectory from the modeled ensemble trajectory
before applying a correction. Compare both at the same note age and valve
history. A solo note should then survive the model unchanged. This subtraction
is a first-order approximation; it cannot reconstruct a missing attack regime.
Keep one playback clock per acoustic source across all mic perspectives.
On wet material, pitch-shifting the entire recording also bends the old room
tail. Test that artifact separately and retain a bypass.

## What would count as better?

- **Sound:** compare blind, gain-matched renders against held-out real
  performances. Use one fixed calibration per excerpt across its full length;
  normalizing each chord separately would erase the effect. Ask separately
  about resemblance, preference and objectionable artifacts. Include an
  unmodified sampler, a global modulation control and a hidden repeat.
  Use [ITU-R BS.1116](https://www.itu.int/rec/R-REC-BS.1116/en) for small
  processing impairments and [BS.1534](https://www.itu.int/rec/R-REC-BS.1534/en)
  for wider quality differences. A different performance is a musical
  comparator, not a sample-identical reference for either protocol.
- **Performance:** at 48 kHz, 64 frames buy 1.33 ms for the entire callback.
  Compare maximum and high-percentile render times, misses, resident memory,
  cold and warm time to first playable note, and sustained capacity at a fixed
  output layout. Count physical pipes, sample streams and release tails
  separately. Publish hardware, buffer settings, duration and event log.
- **Usability:** give a first-time player an unmapped console. Time the path
  to playing two manuals and pedal, saving a piston and recalling it after a
  restart. Count failed attempts, assistance and wrong-note states. Repeat on
  the competing players with the same hardware and counterbalance order.

The 10× ambition can be tested directly for seconds, bytes or failure rates
where the denominator is meaningful. A preference score has no such ratio.
Report listener counts and uncertainty, including cases where the plain
sampler wins. If only the isolated probe benefits, test whether the benefit
survives a complete musical phrase before spending the real-time budget.
