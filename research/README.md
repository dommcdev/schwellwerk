# Schwellwerk research

**[Primary source recovery and library queue](source-recovery/README.md)** —
recovered full texts, measurements, and remaining priorities.

**[Second-pass evidence and corrections](deep-dives/README.md)** — start
here before relying on numerical claims or implementing the proposals below.

**Start with [the held-pipe experiment](00-first-experiment.md).** Play a
note, add a chord elsewhere, then let the chord go. What should happen to
the note you never released? That question connects the organ builder's
wind system, the organist's touch and the programmer's voice allocator.

## What to build first

**Give each physical pipe one identity.** A key, stop, borrowed rank and
coupler can all request the same pipe. Resolve those routes before starting
audio. On an action that combines requests at one valve, removing one route
must leave the others sounding. Charge the wind system once, even if six
microphones are playing. Keep release tails separate: their continued
audibility does not imply continued air consumption.

**Make the first renderer a reference instrument.** Start with a small set
of contrasting ranks, original tuning, unaltered attacks, stable loops and
the intended release selection. In the [Friesach inspection](34-friesach-sample-analysis.md),
each of the three middle-C pipes had one loop and four release variants.
The Trompete loop lasted 2.76 seconds; its longest release file lasted
5.834 seconds. That file duration is neither a measured reverberation time
nor the pipe's speaking time. Fast repetitions can leave far more tails
than held notes. Benchmark that passage before optimizing sustained chords.

**Add wind only where it explains a difference.** Map regulator, chest and
channel connections explicitly. First fit a single pipe's response to
measured foot pressure; then test whether the network predicts that pressure
under a new registration. Keep intentional celeste beats, recorded mistuning,
temperature drift and transient wind effects separately adjustable. A
different random offset per mic would move the stereo image; locking every
near-unison pair could destroy the registration.

**Choose the room treatment from the recording.** Preserve the perspectives
and duration-dependent releases of a wet set. For close recordings, try
directional early reflections and a shared late field that continues
through key releases. An enclosure on a dry source can change what enters
the room without filtering the reverberation already there. With wet
samples that separation is usually unavailable. Compare against bypass
before adding filtering, synthetic movement or another room.

**Keep the alternatives testable.** The spectral, physical and neural
chapters propose competing approaches. Try a compact modeled sustain on
one well-behaved flue first; compare its memory, CPU and blind listening
results to plain playback. Keep the reed and noisy transient as hard
counterexamples. A smaller file is not necessarily cheaper to render.
Language, UI framework and native format are open decisions.

## Reading map

### The instrument

- [01 Anatomy and glossary](01-organ-anatomy.md) · [30 Stops, national styles and registration](30-stops-styles-registration.md)
- [02 Flue pipes](02-flue-pipe-physics.md) · [03 Reeds](03-reed-pipe-physics.md) · [04 Voicing and scaling](04-voicing-and-scaling.md)
- [05 Real wind systems](05-wind-systems.md) · [06 Computational wind models](06-wind-modeling.md) · [07 Windchests and actions](07-windchests-and-actions.md)
- [08 Pipe interaction](08-pipe-interaction.md) · [09 Tremulants](09-tremulants.md) · [10 Swell boxes](10-swell-boxes.md)
- [12 Tuning and temperaments](12-tuning-temperaments.md) · [32 Natural variation](32-natural-variation.md) · [37 Touch, expression and MIDI](37-touch-expression-midi.md)

### From pipe to listener

- [31 Radiation and spatialization](31-radiation-spatialization.md) · [11 Rooms and reverberation](11-room-acoustics-reverb.md)
- [28 Perceived realism](28-psychoacoustics-realism.md) · [33 Reproduction and low bass](33-reproduction-low-end.md)
- [21 Sample production](21-sample-set-production.md) · [34 Friesach measurements](34-friesach-sample-analysis.md) · [Analysis scripts](scripts/)

### Engine and console

- [13 Physical synthesis](13-physical-modeling.md) · [14 Hybrid and spectral methods](14-hybrid-spectral-modeling.md) · [15 Neural audio](15-neural-audio.md)
- [22 Sample playback](22-sample-playback-engineering.md) · [23 Releases](23-release-modeling.md) · [24 Real-time engineering](24-realtime-audio-engineering.md)
- [25 Technology choices](25-tech-stack.md) · [26 Organ formats and import](26-organ-formats.md) · [27 Console usability](27-console-usability.md)

### Existing instruments and further reading

- [16 GrandOrgue source audit](16-grandorgue-architecture.md) · [17 User reports](17-grandorgue-user-pain-points.md)
- [18 Hauptwerk](18-hauptwerk.md) · [19 Other virtual and digital organs](19-other-vpos-digital-organs.md) · [20 Aeolus source audit](20-aeolus.md)
- [29 Research groups and datasets](29-research-landscape-datasets.md) · [35 Builders and personal sites](35-blogs-personal-sites.md) · [36 Colin Pykett](36-pykett-articles.md)

## Reading the evidence

These are research notes, not a specification. Each chapter numbers its
own sources. For GrandOrgue comparisons, use the revisions in chapter 16:
upstream v3.17.3 and the local `grandorgue-rune` fork differ, notably in
enclosure filtering, interpolation and tremulant processing. For proprietary
products, a documented control is evidence of a feature, not proof of the
internal algorithm. Issue reports identify failure cases, not prevalence.
Keep measurements tied to their instrument, microphone and method; treat
suggested defaults, resource budgets and quality claims as hypotheses until
reproduced. The 10× goal belongs in [AGENTS.md](../AGENTS.md); the listening
and performance protocol in chapter 00 explains how to judge progress.
