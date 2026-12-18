#!/usr/bin/env bash
# Installs Schwellwerk for the current user (Linux x86_64):
#
#   curl -fsSL https://raw.githubusercontent.com/dommcdev/schwellwerk/main/install.sh | bash
#
# Run it again to update. SCHWELLWERK_VERSION=v0.1.0 installs a specific
# release, PREFIX changes where it goes (default ~/.local), and
# `bash -s -- --uninstall` removes it (your organs and XDG settings stay).
set -euo pipefail

repo=dommcdev/schwellwerk
id=dev.schwellwerk.organ
prefix="${PREFIX:-$HOME/.local}"
files=(
  share/applications/$id.desktop
  share/icons/hicolor/scalable/apps/$id.svg
  share/mime/packages/$id.xml
)

refresh() {
  if [[ -d "$prefix/share/mime" ]] && command -v update-mime-database >/dev/null; then
    update-mime-database "$prefix/share/mime" >/dev/null 2>&1 || true
  fi
  if [[ -d "$prefix/share/applications" ]] && command -v update-desktop-database >/dev/null; then
    update-desktop-database -q "$prefix/share/applications" >/dev/null 2>&1 || true
  fi
  touch "$prefix/share/icons/hicolor" 2>/dev/null || true
}

if [[ "${1:-}" == "--uninstall" ]]; then
  rm -f "$prefix/bin/schwellwerk"
  for f in "${files[@]}"; do rm -f "$prefix/$f"; done
  refresh
  echo "Removed Schwellwerk from $prefix."
  exit 0
fi

if [[ "$(uname -s)" != Linux || "$(uname -m)" != x86_64 ]]; then
  echo "Schwellwerk release builds are Linux x86_64 only. Build from source instead." >&2
  exit 1
fi

if [[ -n "${SCHWELLWERK_VERSION:-}" ]]; then
  url="https://github.com/$repo/releases/download/$SCHWELLWERK_VERSION/Schwellwerk-x86_64.AppImage"
else
  url="https://github.com/$repo/releases/latest/download/Schwellwerk-x86_64.AppImage"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
echo "Downloading $url"
curl -fL --progress-bar -o "$tmp/app" "$url"
chmod +x "$tmp/app"

# The launcher, icon and MIME definitions come from inside the AppImage.
(cd "$tmp" && for f in "${files[@]}"; do ./app --appimage-extract "usr/$f" >/dev/null; done)

install -Dm755 "$tmp/app" "$prefix/bin/schwellwerk"
for f in "${files[@]}"; do install -Dm644 "$tmp/squashfs-root/usr/$f" "$prefix/$f"; done
# Launchers often omit ~/.local/bin from PATH, so point Exec at the installed binary.
sed -i "s|^Exec=schwellwerk |Exec=\"$prefix/bin/schwellwerk\" |" "$prefix/share/applications/$id.desktop"
refresh

echo "Installed Schwellwerk to $prefix/bin/schwellwerk."
case ":$PATH:" in
  *":$prefix/bin:"*) ;;
  *) echo "Add $prefix/bin to your PATH to run \`schwellwerk\` from a terminal." ;;
esac
