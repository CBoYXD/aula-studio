#!/bin/sh
# Local install for a Linux desktop. No root privileges or startup services.
set -eu
cd "$(dirname "$0")"
if [ -f Cargo.toml ]; then
    cargo build --release --locked
    source_bin="${CARGO_TARGET_DIR:-target}/release/aula"
elif [ -f ./aula ]; then
    source_bin=./aula
else
    printf '%s\n' 'Run install.sh inside the extracted Linux release or the source tree.' >&2
    exit 1
fi

bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$bin" "$data/applications"
temp="$(mktemp "$bin/.aula.XXXXXX")"
trap 'if [ -f "$temp" ]; then unlink "$temp"; fi' EXIT
install -m755 "$source_bin" "$temp"
mv -fT "$temp" "$bin/aula"
install -Dm644 assets/aula-studio.png "$data/icons/hicolor/512x512/apps/aula-studio.png"
install -Dm644 assets/aula-studio.svg "$data/icons/hicolor/scalable/apps/aula-studio.svg"
for file in LICENSE NOTICE.md licenses/*.txt; do
    install -Dm644 "$file" "$data/doc/aula-studio/$file"
done
# Quote an absolute path because the graphical session may have a different PATH.
exe="$(printf '%s' "$bin/aula" | sed 's/\\/\\\\\\\\/g; s/["$`]/\\\\&/g; s/%/%%/g')"
cat > "$data/applications/aula-studio.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Aula Studio
Comment=Independent configurator for the AULA F75 keyboard and lighting
Icon=aula-studio
Exec="$exe"
Terminal=false
Categories=Settings;HardwareSettings;
StartupWMClass=aula-studio
DESKTOP
printf 'Installed %s\n' "$bin/aula"
