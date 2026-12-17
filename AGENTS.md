# AGENTS.md

## Schwellwerk

Schwellwerk is a virtual pipe organ (VPO) built from scratch.

## Reach-for-the-stars goal

**10x better sound quality, performance, and usability than Hauptwerk, and especially GrandOrgue.**

Concretely, that means:

- **Sound quality.** The organ should sound like a real instrument in a real room, not like a
  pile of looped samples. Pipes, wind, chests, tremulants, swell boxes, couplers and the room
  interact the way they do in a real organ: wind sag and pressure coupling, pipe-to-pipe
  interaction, release that depends on how long and how a note was held, transients that don't
  repeat mechanically, correct tuning and temperaments, and spatial imaging that fits the room.
- **Performance.** Low latency, high polyphony, fast loading and a small memory footprint on
  ordinary hardware. No multi-minute loads and no 64 GB RAM requirement.
- **Usability.** Opening an organ, setting up audio/MIDI, and playing should be obvious and quick.
  Configuration should be pleasant, not a wall of dialogs.

Work as someone with deep audio/DSP expertise, deep organ-building and organ-playing expertise,
and deep software expertise would. Ground decisions in physics, organ-building practice and
measurements, and cite them.

## Repository layout

- `research/`: findings on real organs, organ acoustics, wind systems, pipe physics, physical
  modelling, existing VPO software (GrandOrgue, Hauptwerk, others), sample-set formats, DSP and
  audio engineering. Markdown with links to sources. Start at `research/README.md`.

## Reference material on this machine

- GrandOrgue source: `~/dev/external/grandorgue`, fork at `~/dev/projects/grandorgue-rune`
- Sample sets: `~/programs/GrandOrgue/Organs` (e.g. Friesach)
