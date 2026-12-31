#!/usr/bin/env bash
# Package the CLI and windowed application from one locked source tree.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/build-paths.sh
source scripts/build-paths.sh
platform="${1:?Use linux or windows}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
case "$platform" in
    linux) suffix=tar.gz; exe= ;;
    windows) suffix=zip; exe=.exe ;;
    *) echo "Only linux and windows are supported" >&2; exit 2 ;;
esac
target_args=()
build="${CARGO_TARGET_DIR:-target}"
if [[ -n "${AULA_BUILD_TARGET:-}" ]]; then
    target_args=(--target "$AULA_BUILD_TARGET")
    build="$build/$AULA_BUILD_TARGET"
fi
name="aula-studio-$platform-x86_64"
mkdir -p dist
tmp="$(mktemp -d dist/.stage.XXXXXXXX)"
trap 'rm -rf -- "$tmp"' EXIT
stage="$tmp/$name"
mkdir -p "$stage/assets"
cp -R LICENSE NOTICE.md README.md CHANGELOG.md CONTRIBUTING.md SECURITY.md commands.txt licenses examples docs "$stage/"
cp assets/aula-studio.svg assets/aula-studio.png assets/effects.png assets/macros.png "$stage/assets/"
cargo build --release --locked "${target_args[@]}"
cp "$build/release/aula$exe" "$stage/"
if [[ "$platform" == windows ]]; then
    cargo build --release --locked "${target_args[@]}" --features windows-gui
    cp "$build/release/aula.exe" "$stage/Aula Studio.exe"
    if command -v bsdtar >/dev/null; then
        bsdtar -a -cf "$tmp/$name.zip" -C "$tmp" "$name"
    else
        # Windows ships the libarchive implementation as tar.exe.
        (cd "$tmp" && /c/Windows/System32/tar.exe -a -cf "$name.zip" "$name")
    fi
else
    cp install.sh 70-aula-studio.rules "$stage/"
    chmod 755 "$stage/install.sh" "$stage/aula"
    tar --owner=0 --group=0 --numeric-owner -czf "$tmp/$name.tar.gz" -C "$tmp" "$name"
fi
mv "$tmp/$name.$suffix" "dist/$name.$suffix"
printf 'Packaged Aula Studio %s in dist/%s.%s\n' "$version" "$name" "$suffix"
