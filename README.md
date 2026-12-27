[![CI](https://github.com/dommcdev/schwellwerk/actions/workflows/ci.yml/badge.svg)](https://github.com/dommcdev/schwellwerk/actions/workflows/ci.yml)

# Schwellwerk

A from-scratch Rust virtual pipe organ (VPO) combining real Hauptwerk sample sets with physics-grounded organ systems, real-time hybrid disk streaming, and a native [Rune](https://github.com/anomalyco/rune) interface.

## Highlights

- **Physics-grounded organ acoustics:**
  - Coupled pneumatic wind network validated against Koenig (2026) measurements (`Pg`/`Pf` RK4 solver + recording-condition wind delta), separating **flue vs. reed** wind pitch/amplitude/brightness response plus **slider-chest shared-groove coupling** and ambient church temperature drift (`+3.0 c/°C` flues vs. `+0.3 c/°C` reeds).
  - Organic **natural pipe life** (phase-locked tracker-action onset spread, micro-variation, and slow thermal wander), optional velocity-sensitive pallet-opening onset shaping, short-note staccato release scaling, embedded releases, and seamless multi-loop progression.
  - Dal Moro (2023) / Braasch (2008) two-path swell box (wall low-pass + slit high-pass + convex opening law + direct-to-diffuse DRR shift).
  - Multichannel NCC phase-aligned release transitions and 32-tap adaptive Kaiser-sinc resampling with an `f64` continuous phase accumulator and 4-way unrolled FMA inner loop.
  - 9 live historical temperaments + continuous `A4` reference pitch (`380–480 Hz`) updating held notes live with zero sample reload.
  - Windchest-scoped mechanical & wave tremulants, 4 pre-allocated acoustic room spaces (**Intimate Chapel**, **Warm Parish Church / St. Jakobus**, **Symphonic Hall**, **Grand Cathedral**) with live decay/warmth/early/wet controls, complex-packed FFT custom WAV IR hot-swapping, 3-band RBJ mastering EQ, and transparent soft-knee tutti limiter.
- **Fast loading & low RAM:** Parallel single-open hybrid attack-resident + lock-free block-staged async disk streaming cuts RAM by 45–68%, loads Lemmer in **0.09 s** and full 22.8 GB Friesach (12,726 WAVs) in **3.0 s**, and renders 64-frame @ 48 kHz callbacks in **~83 µs mean** with mathematically verified zero RT heap allocations.
- **Hauptwerk XML & GrandOrgue ODF native:** Directly imports unencrypted Hauptwerk sample sets (`.Organ_Hauptwerk_xml`, `.CustomOrgan_Hauptwerk_xml`, `_Include`, CODM, 3-D pipe coordinates, multi-perspective layers) and GrandOrgue `.organ` ODFs (`REF:` borrowing, `[General###]` combinations, multi-release/tremulant samples).
- **Complete VPO console & workflow:** Live per-rank voicing (volume, tuning, brightness, release), 1-click MIDI Learn for manuals, split ranges, expression pedals, stops, couplers, tremulants, pistons, and stepper, unlimited Recital Sequencer, automatic Crescendo (Walze) pedal, zero-reload audio device/buffer hot-swapping, lock-free 24-bit stereo WAV live recording, and Standard MIDI File (`.mid`) playback.
- **Panels-as-tabs Rune workspace:** Dockable tabs (`Organs`, `Console`, `Stops`, `Settings`, `Diagnostics`) that reorder, split side-by-side/vertically, or pop out into separate windows.
- **XDG Base Directory compliant:**
  - Config: `~/.config/schwellwerk/config.json` (`$XDG_CONFIG_HOME`)
  - Organs & IRs: `~/.local/share/schwellwerk/{organs,ir}/` (`$XDG_DATA_HOME`)
  - Cache: `~/.cache/schwellwerk/` (`$XDG_CACHE_HOME`)

## Install (Linux x86_64)

```sh
curl -fsSL https://raw.githubusercontent.com/dommcdev/schwellwerk/main/install.sh | bash
```

Installs the portable AppImage to `~/.local/bin/schwellwerk` along with a desktop launcher, icon, and `.Organ_Hauptwerk_xml` MIME associations (no `libfuse2` required).

- **Update:** re-run the same command.
- **Pin a version:** `SCHWELLWERK_VERSION=v0.1.0 curl -fsSL https://raw.githubusercontent.com/dommcdev/schwellwerk/main/install.sh | bash`
- **Custom prefix:** `PREFIX=/opt/schwellwerk ...`
- **Uninstall:** `curl -fsSL https://raw.githubusercontent.com/dommcdev/schwellwerk/main/install.sh | bash -s -- --uninstall` (your organs and XDG config are preserved).

Prebuilt AppImages and `schwellwerk-cli` tarballs are also attached to [GitHub Releases](https://github.com/dommcdev/schwellwerk/releases).

## Build from source

On Ubuntu/Debian:

```sh
sudo apt-get install -y libasound2-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev pkg-config
```

Run tests and launch the UI:

```sh
cargo test --workspace
cargo run --release --manifest-path crates/schwellwerk-ui/Cargo.toml
```

Build a local AppImage:

```sh
./scripts/build-appimage.sh
```

## Cutting a release

Push a version tag (`v*`) and GitHub Actions will build `Schwellwerk-x86_64.AppImage`, `schwellwerk-cli-x86_64-linux.tar.gz`, and `SHA256SUMS.txt` on Ubuntu 22.04 and publish the GitHub Release:

```sh
git tag v0.1.0
git push origin v0.1.0
```
