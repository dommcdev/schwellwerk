# Schwellwerk References

Use [PLAN.md](PLAN.md) for decisions and roadmap, and [TODO.md](TODO.md) for the active queue. This file lists the crate map, commands, and local reference material.

## Source map

| Path | Responsibility |
| --- | --- |
| `crates/schwellwerk-core` | Pipe/rank/stop/manual/windchest/enclosure/tremulant model, console routing, combinations, temperaments |
| `crates/schwellwerk-dsp` | Wind network ODE & `GrooveFootState`, Dal Moro swell box, 32-tap sinc resampler, multichannel NCC release aligner, FFT partitioned convolver, St. Jakobus room engine, 3-band EQ |
| `crates/schwellwerk-formats` | Hauptwerk `.Organ_Hauptwerk_xml` and GrandOrgue `.organ` importers, WAV/FLAC decoding, Standard MIDI File parser |
| `crates/schwellwerk-engine` | Real-time `OrganEngine`, lock-free `Voice` mixer, hybrid disk streamer, CPAL audio & `midir` live session, 24-bit WAV recorder |
| `crates/schwellwerk-cli` | Headless ODF inspection, DSP benchmarks, offline MIDI rendering, and blind A/B kit generation |
| `crates/schwellwerk-ui` | Native Rune desktop console (separate Cargo workspace manifest) |
| `docs/` | Architecture and UI design notes |

## Common commands

```sh
# Workspace tests and release build
cargo test --workspace
cargo build --release --workspace

# Native UI build and run
cargo build --manifest-path crates/schwellwerk-ui/Cargo.toml --release
cargo run --manifest-path crates/schwellwerk-ui/Cargo.toml --release

# DSP objective benchmarks
target/release/schwellwerk-cli bench-wind
target/release/schwellwerk-cli bench-swell
target/release/schwellwerk-cli bench-room
target/release/schwellwerk-cli bench-release ~/programs/GrandOrgue/Organs/Friesach.organ 20
target/release/schwellwerk-cli bench-stream ~/programs/GrandOrgue/Organs/Friesach.organ 64

# Offline MIDI render (matched registration)
target/release/schwellwerk-cli render-midi \
  ~/programs/GrandOrgue/Organs/Friesach.organ \
  ~/Downloads/friesach-comparison/prelude.mid \
  /tmp/schwellwerk_test.wav \
  --pedal-first \
  --stops "Subbaß 16',Octavbaß 8',Choralbaß 4',HW  Principal 8',Holzflöte 8',Octave 4',Octave 2',Mixtur major"
```

## Local reference material (outside this repo)

| Location | Contents |
| --- | --- |
| `../schwellwerk-research/` | Private research repository (`dommcdev/schwellwerk-research`): 38 topic chapters, `deep-dives/` (Koenig 2026 wind/key data, St. Jakobus SOFA room analysis, Dal Moro swell measurements, extinction/restart, pipe coupling, Friesach census), and recovered primary sources |
| `~/dev/external/grandorgue/` | Upstream GrandOrgue C++ source for ODF/voicing/DSP reference |
| `~/dev/projects/grandorgue-rune/` | Local GrandOrgue fork with headless `libgoengine.so` (`build/appimage/AppDir/usr/lib/libgoengine.so`) for automated GrandOrgue A/B WAV rendering |
| `~/programs/GrandOrgue/Organs/` | Installed sample sets: `Friesach.organ` (Eisenbarth wet, 52 stops / 12,726 WAVs) and `Hauptwerk/Lemmer/` |
| `~/Downloads/friesach-comparison/` | Time-aligned, `-20.0 dBFS` loudness-matched GrandOrgue vs. Schwellwerk comparison WAVs and `prelude.mid` |

## Verification rules

1. Run `cargo test --workspace` and verify zero compiler warnings before committing.
2. Never claim an audible improvement without a loudness-matched (`-20.0 dBFS` RMS), time-aligned A/B check against baseline or GrandOrgue.
3. Keep the real-time audio callback 100% allocation-free and lock-free.
