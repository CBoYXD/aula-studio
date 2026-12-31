# Contributing to Aula Studio

Use Rust 1.97.0 with Cargo, Clippy and rustfmt. Keep user-facing copy in
English. Include a small reproduction and tests for a change in behavior.

## Build

**Linux** needs a C compiler, pkg-config and libudev headers. On Debian or
Ubuntu install `build-essential pkg-config libudev-dev desktop-file-utils`.
On Arch install `base-devel pkgconf systemd-libs desktop-file-utils`.
A graphical session requires OpenGL and X11 or Wayland. Audio playback effects
use `pactl` and `parec`. File selection uses a desktop portal.

**Windows** uses the x86-64 MSVC Rust toolchain. Install the Visual Studio
Build Tools with Desktop development with C++ and a Windows SDK. The build
script uses the SDK resource compiler for icon and version data.

```sh
cargo build --release --locked
cargo run --release --locked -- --help
```

The standard build provides both the GUI and CLI. On Windows use
`cargo build --release --locked --features windows-gui` for a separate
windowed executable. Copy the console build first since the output names
are identical.

## Check a change

```sh
cargo fmt --all --check
cargo clippy --release --locked --all-targets --all-features -- -D warnings
cargo test --release --locked
```

Tests use sample data and temporary folders. No physical device, login
service or audio capture is required. For transport changes, cover missing
reports, lengths and readback failures. State which transport and firmware
were actually exercised. Avoid testing writes on someone else's keyboard.
Remove personal settings, usernames and device serials from screenshots.

## Package

Use Bash on Linux or Git Bash on Windows. Replace `linux` with `windows`
on a Windows host.

```sh
bash scripts/package.sh linux
bash scripts/smoke.sh linux
```

The scripts build the locked release, assemble `dist/`, extract the archive
and run offline CLI checks. Linux also tests the local installer and desktop
entry. Windows packages both executables. The two binaries use the same source.

When changing dependencies, update Cargo.lock and run `scripts/notices.sh`
on Linux with `cargo-about 0.9.3`. If a package has only a generic MIT
template, locate its original license at the revision in the crate's
`.cargo_vcs_info.json` or in the crate itself. Keep the exact package name
and version on a line indented by two spaces with its upstream notice in
[`licenses/SUPPLEMENTAL-NOTICES.txt`](licenses/SUPPLEMENTAL-NOTICES.txt).
Review native libraries and bundled fonts as well as the generated notices.
Update [NOTICE.md](NOTICE.md) and the embedded list in `src/notices.rs` when
adding license files. Regenerate icon files from the project's SVG with
`assets/render-icons.sh` using librsvg and ImageMagick.

## Cut a release

1. Update Cargo.toml, Cargo.lock, CHANGELOG.md and `docs/releases/vX.Y.Z.md`.
   Check the links in the release notes.
2. Run the checks, review the archives, and wait for the Linux and Windows
   jobs on main to pass.
3. Create an annotated `vX.Y.Z` tag on that commit and push it to origin.
4. The Release workflow checks the version and notes, calls CI on the tag,
   verifies both archives, generates `SHA256SUMS` and publishes them together.
   The publish job alone has write access to repository contents.
5. Download both assets and verify the checksums. For a failed run, correct
   the issue and retry the tag workflow if the published source is unchanged.
   Use a new version for changes to an existing release.
