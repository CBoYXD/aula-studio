<p align="center"><img src="assets/aula-studio.png" alt="" width="88"></p>
<h1 align="center">Aula Studio</h1>
<p align="center">Independent configurator for AULA F75. Not affiliated with or endorsed by AULA.</p>
<p align="center">
  <a href="https://github.com/CBoYXD/aula-studio/actions/workflows/ci.yml"><img alt="Linux and Windows CI" src="https://github.com/CBoYXD/aula-studio/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/CBoYXD/aula-studio/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CBoYXD/aula-studio?color=2979e6"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-329866"></a>
</p>

![Aula Studio showing the Orbit effect on an F75](assets/effects.png)

Adjust wireless sleep, remap keys, record macros and preview lighting over
**USB or the 2.4 GHz receiver**. The Rust desktop app and CLI run on Linux
and Windows. Use one standard F75 at a time.

| Download for x86-64 | Included |
| --- | --- |
| [Linux · tar.gz](https://github.com/CBoYXD/aula-studio/releases/latest/download/aula-studio-linux-x86_64.tar.gz) | Desktop app, CLI, local installer, icons and udev rules |
| [Windows · zip](https://github.com/CBoYXD/aula-studio/releases/latest/download/aula-studio-windows-x86_64.zip) | Windowed `Aula Studio.exe` and terminal `aula.exe` |

[Release notes and checksums](https://github.com/CBoYXD/aula-studio/releases/latest) · [Feature comparison](docs/comparison.md) · [CLI reference](commands.txt) · [Build from source](CONTRIBUTING.md)

## First launch

**Windows** — Extract the entire ZIP to a permanent folder. Open **Aula Studio.exe**.
For terminal commands, open PowerShell in that folder and run `.\aula.exe status`.
Adding the folder to your user PATH makes `aula` available elsewhere. The
binaries are unsigned.

**Linux** — Extract the archive, open the extracted folder and run `./install.sh`
as your desktop user. The installer puts `aula` in `~/.local/bin` and adds a
menu entry. Include `~/.local/bin` in your PATH. To grant the active local
session access to the F75, install the included rules once, then reconnect
the cable or receiver.

```sh
sudo install -m644 70-aula-studio.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
aula
```

If the keyboard is asleep, press a key and click **Reconnect**. Close any
other keyboard configurator. `aula doctor` checks the readable blocks without
changing settings. USB takes priority when both transports are available.
Set `AULA_TRANSPORT` to `usb` or `radio` to select one explicitly.

| Device | Support |
| --- | --- |
| F75 receiver · `3554:FA09` | Read on a physical keyboard under Linux |
| F75 wired · `258A:010C` | Implemented, needs physical confirmation on this release |
| Bluetooth, F75 HE, Max and other variants | Unsupported |

Hardware writes, Windows HID and audio playback, and behavior across a real
sign-in still need wider hardware testing. Check the [verification notes](docs/comparison.md#verification)
before making changes. Keep a backup, especially when trying macros.

## Make the keyboard yours

- **Power** shows battery and connection. Set wireless sleep from one to
  twenty minutes or try **Never**. A longer timeout costs battery life.
  Debounce is adjustable from 1 to 5 ms.
- **Onboard** offers 18 firmware effects, Custom and Off. Adjust available
  palettes, speed and brightness, or paint keys by dragging. Some firmware
  versions hide or ignore individual modes.
- **Key mapping** supports Default, FN1, FN2 and Tap where readable. Search
  keyboard, shortcut, mouse, media and lighting actions. Restore a single
  key or layer from its original snapshot. The physical Fn key is reserved.
- **Device** shows readable layers, macro memory and a visual key tester.
  Keys held down turn blue and previously detected keys stay green. Changing
  windows clears the test.

Edits stay in a draft until **Apply changes**. Open **Profiles → Keyboard**
to review the differences. A write checks the affected blocks for concurrent
changes, saves **Previous**, then reads back each written block. Updates to
multiple blocks can be interrupted. If verification fails, refresh and inspect
the device before deciding whether to restore a backup.

## Keep an effect

| What you want | In Effects |
| --- | --- |
| Try it on screen | Click a tile. Browse Motion, Reactive or Audio. |
| Try it on the F75 | Click **Preview on keyboard**, then **Stop preview** to return. |
| Keep it moving when the window closes | Choose **Set as default**. The player starts now and at desktop sign-in. |
| Keep the colors on another computer | Choose **Use still frame**, then **Apply changes**. This stores one static Custom frame. |
| Go back to firmware lighting | Choose **Use onboard lighting** to remove the desktop default. |

All **28 desktop effects** use the computer to send frames. Save multiple
variations in **Profiles → Live effects**. The receiver has a smaller color
budget than USB. Continuous playback can reduce battery life.

**Audio** offers 12 effects with smoothing and intensity controls. Idle
previews use sample levels. Live playback uses the system output monitor.
Linux needs `pactl` and `parec`. Windows uses WASAPI loopback.
**Reactive** effects use the focused preview window for keyboard events
and clicks. Background playback uses automatic pulses.

Linux sign-in playback uses `aula-studio-effects.service` in a systemd user
session with `graphical-session.target`. Windows uses the current user's
`AulaStudioLighting` startup entry. Use `aula anim clear` before uninstalling
or moving an installation with a saved default.

## Macros and profiles

![Editing a two-step shortcut with timings and a playback count](assets/macros.png)

In **Macros**, click **Record** and type in the editor. Press Esc to finish.
Add or reorder steps and adjust hold times and delays. **Preview** highlights
each step without injecting input. Choose a key and layer, then **Assign key**
and **Apply changes**. All four layers and macro memory must be readable.
Mouse steps and repeat modes depend on the firmware.

**Profiles** stores keyboard snapshots, live effect presets and macros as
separate JSON libraries. Import and export work offline. Try the
[example macro](examples/select-and-copy.json) and
[effect preset](examples/blue-scanner.json). Review files before applying
them. A macro can send shortcuts and text.

Local files live in `~/.config/aula-studio` on Linux and `%APPDATA%\Aula Studio`
on Windows. **Original** is the first snapshot. **Extended** preserves newly
supported layers for upgrades from an older version. **Previous** holds the
most recent pre-write snapshot. Backups belong to the local installation and
are shared across transports.

## Terminal

```sh
aula status
aula doctor
aula backup "Before editing"
aula profile diff Original
aula anim list
aula anim start Orbit --speed 1.25 --time 15
aula preset import examples/blue-scanner.json Night
aula anim default --preset Night
aula anim clear
```

Run `aula --help` for [all commands](commands.txt). The CLI writes requested
hardware changes immediately. Use `aula audio list` to find playback outputs
and `AULA_SINK` to select one for foreground playback.

## Project

Read the [contribution guide](CONTRIBUTING.md) or
[report a problem](https://github.com/CBoYXD/aula-studio/issues/new/choose).
The original code and app icon are licensed under [MIT](LICENSE).
Open **Device → Licenses** or run `aula licenses` to read the licenses offline.
See [notices and credits](NOTICE.md) for third-party terms and trademarks.
The idea grew out of
[AULA F75 Linux](https://github.com/daschinmoy21/aula-f75-linux) and the
[aula-f75 CLI](https://github.com/lukatasev/aula-f75).
