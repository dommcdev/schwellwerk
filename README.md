# Schwellwerk

Schwellwerk is a fast, native virtual pipe organ (VPO) written in Rust. It pairs a physics-grounded audio engine with a clean, low-latency console built on [Rune](https://github.com/anomalyco/rune).

Schwellwerk is under active development. We benchmark its DSP and compare loudness-matched renders against GrandOrgue and real organ measurements.

## Install

### Linux

Install into `~/.local`:

```sh
./install.sh
```

Or build from source below.

## Features

- **Play existing sample sets.** Load Hauptwerk (`.Organ_Hauptwerk_xml`) and GrandOrgue (`.organ`) organs with WAV and lossless FLAC samples, streaming audio on demand in under 2 seconds.
- **Coupled organ physics.** Trunk, chest, and slider-chest groove wind modeling with separate flue and reed responses, Dal Moro two-path swell enclosures, multichannel NCC release alignment, and 32-tap sinc resampling.
- **Acoustics and voicing.** Built-in stereo FFT convolution reverb (4 room presets + custom IRs), 3-band EQ, Mid/Side width, per-rank and per-pipe fine voicing, custom 12-note temperaments, and ambient temperature drift.
- **Full console workflow.** Live audio device/buffer hot-swap, MIDI Learn for stops/couplers/tremulants/pistons/crescendo, divisional & general combinations, unlimited recital stepper, MIDI file playback, and 24-bit WAV recording.
- **Script and benchmark** with `schwellwerk-cli` for offline MIDI rendering, blind A/B kits, and DSP validation.

## Developing

Install [stable Rust](https://rustup.rs/) and clone the repository.

```sh
git clone https://github.com/dommcdev/schwellwerk.git
cd schwellwerk
cargo test --workspace
cargo build --release --workspace
```

To build and launch the native console UI:

```sh
cargo run --manifest-path crates/schwellwerk-ui/Cargo.toml --release
```

To inspect an organ or render a MIDI file from the command line:

```sh
target/release/schwellwerk-cli inspect /path/to/organ.organ
target/release/schwellwerk-cli render-midi /path/to/organ.organ song.mid out.wav --pedal-first
```

See the [project plan](PLAN.md), [current tasks](TODO.md), and [references](REFERENCES.md).

## License

Dual-licensed under MIT or Apache-2.0.
