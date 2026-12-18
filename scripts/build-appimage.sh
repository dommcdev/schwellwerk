#!/usr/bin/env bash
# Builds Schwellwerk as a portable Linux x86_64 AppImage at:
#   build/appimage/Schwellwerk-x86_64.AppImage
#
# ALSA, graphics drivers, Wayland/X11, and glibc are resolved from the host
# system at runtime. The static AppImage runtime does not require libfuse2.

set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
out="${OUT_DIR:-$root/build/appimage}"
appdir="$out/AppDir"
tools="$out/tools"
id="dev.schwellwerk.organ"
name="Schwellwerk-x86_64.AppImage"

mkdir -p "$tools"

cargo build --release --locked --manifest-path "$root/crates/schwellwerk-ui/Cargo.toml"

rm -rf "$appdir"
install -Dm755 "$root/crates/schwellwerk-ui/target/release/schwellwerk-ui" "$appdir/usr/bin/schwellwerk"
install -Dm644 "$root/packaging/linux/$id.desktop" "$appdir/usr/share/applications/$id.desktop"
install -Dm644 "$root/packaging/linux/$id.svg" "$appdir/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "$root/packaging/linux/$id.xml" "$appdir/usr/share/mime/packages/$id.xml"

fetch() {
  [[ -x "$tools/$1" ]] || { curl -fsSL -o "$tools/$1" "$2" && chmod +x "$tools/$1"; }
}
fetch linuxdeploy https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
fetch appimagetool https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage

export APPIMAGE_EXTRACT_AND_RUN=1
"$tools/linuxdeploy" --appdir "$appdir" \
  --executable "$appdir/usr/bin/schwellwerk" \
  --desktop-file "$appdir/usr/share/applications/$id.desktop" \
  --icon-file "$appdir/usr/share/icons/hicolor/scalable/apps/$id.svg"

# appimagetool expects .DirIcon to point directly to a valid icon path inside AppDir.
ln -sf "usr/share/icons/hicolor/scalable/apps/$id.svg" "$appdir/.DirIcon"

ARCH=x86_64 "$tools/appimagetool" --no-appstream "$appdir" "$out/$name"
echo "Built $out/$name"
