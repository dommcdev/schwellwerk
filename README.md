[![CI](https://github.com/dommcdev/schwellwerk/actions/workflows/ci.yml/badge.svg)](https://github.com/dommcdev/schwellwerk/actions/workflows/ci.yml)

# Schwellwerk

A from-scratch Rust virtual pipe organ (VPO) combining real Hauptwerk sample sets with physics-grounded organ systems, real-time hybrid disk streaming, and a native [Rune](https://github.com/anomalyco/rune) interface.

## Highlights

- **Physics-grounded organ acoustics:**
  - Coupled pneumatic wind network validated against Koenig (2026) measurements (`Pg`/`Pf` RK4 solver + recording-condition wind delta).
  - Dal Moro (2023) / Braasch (2008) two-path swell box (wall low-pass + slit high-pass + convex opening law + direct-to-diffuse DRR shift).
  - Multichannel NCC phase-aligned release transitions and 32-tap adaptive Kaiser-sinc resampling with an `f64` continuous phase accumulator.
  - 9 live historical temperaments + continuous `A4` reference pitch (`380–480 Hz`) with zero sample reload.
  - Causal mechanical tremulants, 3-D image-source early reflections + 8-channel unitary Hadamard FDN room engine, and custom stereo WAV impulse response convolution.
- **Fast loading & low RAM:** Hybrid attack-resident + lock-free async disk streaming cuts RAM by ~56% and loads full sample sets in ~1 second with zero heap allocations on the audio callback.
- **Hauptwerk XML native:** Directly imports unencrypted Hauptwerk sample sets (`.Organ_Hauptwerk_xml`, `.CustomOrgan_Hauptwerk_xml`, `_Include` composites, CODM, multi-perspective layers, wind compartments, and combinations).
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
