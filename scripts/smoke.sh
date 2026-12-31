#!/usr/bin/env bash
# Run the packaged CLI on the build host. Never open a keyboard in CI.
set -euo pipefail
cd "$(dirname "$0")/.."
platform="${1:?Use linux or windows}"
name="aula-studio-$platform-x86_64"
tmp="$(mktemp -d dist/.smoke.XXXXXXXX)"
trap 'rm -rf -- "$tmp"' EXIT
case "$platform" in
    linux)
        tar -xzf "dist/$name.tar.gz" -C "$tmp"
        HOME="$PWD/$tmp/home" XDG_DATA_HOME="$PWD/$tmp/home/share" "$tmp/$name/install.sh"
        bin="$tmp/home/.local/bin/aula"
        desktop-file-validate "$tmp/home/share/applications/aula-studio.desktop"
        cmp assets/aula-studio.png "$tmp/home/share/icons/hicolor/512x512/apps/aula-studio.png"
        cmp assets/aula-studio.svg "$tmp/home/share/icons/hicolor/scalable/apps/aula-studio.svg"
        ;;
    windows)
        /c/Windows/System32/tar.exe -xf "dist/$name.zip" -C "$tmp"
        test -s "$tmp/$name/Aula Studio.exe"
        bin="$tmp/$name/aula.exe"
        ;;
    *) exit 2 ;;
esac
expected="$(sed -n 's/^version = "\(.*\)"/Aula Studio \1/p' Cargo.toml)"
[[ "$("$bin" --version | tr -d '\r')" == "$expected" ]]
[[ "$("$bin" anim list | wc -l)" -eq 28 ]]
[[ "$("$bin" effect list | wc -l)" -eq 20 ]]
"$bin" --help
"$bin" macro check "$tmp/$name/examples/select-and-copy.json"
"$bin" preset check "$tmp/$name/examples/blue-scanner.json"
if "$bin" macro check "$tmp/$name/examples/blue-scanner.json" 2> "$tmp/invalid-macro.log"; then
    echo 'An effect preset was incorrectly accepted as a macro' >&2
    exit 1
fi
for file in LICENSE NOTICE.md licenses/*.txt; do
    test -s "$file"
    cmp "$file" "$tmp/$name/$file"
    if [[ "$platform" == linux ]]; then
        cmp "$file" "$tmp/home/share/doc/aula-studio/$file"
    fi
done
for file in assets/aula-studio.{svg,png} assets/{effects,macros}.png; do
    cmp "$file" "$tmp/$name/$file"
done
"$bin" licenses > "$tmp/notices.txt"
test -s "$tmp/notices.txt"
