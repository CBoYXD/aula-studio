# AULA F75 driver comparison

This comparison covers the standard three-mode F75. It compares the
[AULA Windows driver](https://www.aulastar.com/keyboard/) with Aula Studio
0.1.0. AULA ships several products with similar names. Check the USB IDs
before using any configurator.

## What was checked

The reference was the F75 download (entry 548) from the manufacturer's
keyboard page, identified by `Ver=0x200` in `app/Cfg.ini`. The package was
extracted for inspection without running the installer.

```text
SHA-256  f9938e1e365114101f5963ef7826fbb554ab8fcc4ea4ce792a96458c456ad886
```

The F75-specific `app/Dev/kb/1/KB.ini` identifies wired `258A:010C` and
wireless `3554:FA09`. Its option tables describe the sleep timer, debounce
control, key matrix and lighting. The English resources under
`app/Text/en/text.xml` describe the editor. Shared mouse controls in those
resources do not establish F75 capabilities. This [F75 software walkthrough](https://club.dns-shop.ru/amp/review/t-115-klaviaturyi/176650-obzor-klaviaturyi-aula-f75-cedar-green/)
also shows the vendor interface. The [product manual](https://www.aulastar.com/uploads/soft/20241113/1-241113162Z3364.pdf)
covers keyboard shortcuts.

## Feature matrix

| Area | AULA reference | Aula Studio |
| --- | --- | --- |
| App | Windows configurator | Native Linux and Windows editor plus a CLI |
| Connections | USB and receiver IDs in the F75 configuration | USB and 2.4 GHz, with an explicit transport override |
| Wireless sleep | Nine configured intervals from 60 to 1200 seconds | The same nine intervals plus a request to disable sleep. Firmware may still sleep. |
| Power and switches | Battery and debounce controls depend on the model | Battery readout, 1–5 ms debounce and block diagnostics |
| Onboard lighting | 18 effect definitions, Custom and Off. A model mask can hide entries. | All 18 IDs, Custom and Off. Brightness, speed and palettes where applicable. |
| Per-key colors | Custom lighting and saved profiles | Brush, fill, gradient, rainbow and one-click capture of a still frame from an animation |
| Desktop effects | 11 named music modes in the English resources | 28 original effects across 13 motion, 3 reactive and 12 audio choices, with previews and saved presets |
| Music | Output audio, gain and smoothing controls | Playback output analysis, smoothing, intensity, mirroring and accent controls on selected effects |
| Key mapping | Default, FN1, FN2, Tap, multimedia, mouse, commands and shortcuts | Four readable layers, searchable assignments and CLI control. The physical Fn key is protected. |
| Macros | Record and edit, set delays, choose repeat behavior and add mouse actions | Focused recording, manual steps, hold times, delays, movement, wheel, visual preview, three repeat modes and memory checks |
| Profiles | Vendor-specific files with import and export | Portable JSON libraries, offline validation, automatic snapshots and a change list before applying |
| Recovery | Reset controls and update dialogs | Restore keys, layers or a saved profile. A failed write reports the affected operation. |
| Diagnostics | Connection and device information | Read-only `aula doctor`, key tester and layer and macro-memory availability |

The counts describe named options. They say nothing about whether every
firmware revision enables them. In particular, the vendor package lists
`LedOpt1` through `LedOpt20` and a separate `LedMask`. Some keyboards can
ignore selected options. The 12 audio scenes in Aula Studio have their own
visual designs.

## Where Studio goes further

- Load any desktop preset from a terminal, preview it for a fixed duration
  or keep it playing across sign-in. Save a single frame as an onboard
  color layout when the keyboard has to move to another computer.
- Compare a snapshot before restoring it. Both the GUI and CLI check the
  affected blocks against a fresh read and verify the bytes after writing.
  A macro update also checks all four layers and verifies the macro bank
  before activating a new binding.
- Build macros and lighting presets offline. A visual preview follows the
  timing of the sequence without sending keystrokes to the OS.
- Diagnose a missing report independently of the other settings. Check
  key events without installing a system-wide keyboard hook.

## Differences and limits

- The app is English-only. It does not flash firmware, perform a destructive
  factory reset, import proprietary AULA profiles or `.mcr` files, or run
  the vendor's updater. Use the manufacturer's support channel for firmware.
- Bluetooth and alternate F75 versions are outside the tested protocol.
  The presence of a readable layer does not prove that its activation
  shortcut is available on a particular board.
- Macro files support ordered steps and modifier chords. Overlapping ordinary
  keys become adjacent steps. The editor preserves unrelated records it
  cannot represent and refuses to reinterpret them. Mouse movement and
  repeat modes require device support. A macro can contain sensitive input.
- The F75 receives live animation frames from the computer. Continuous
  playback uses more power and may interfere with media controls on some
  receivers. Stop playback to troubleshoot. Background reactive effects use
  automatic pulses. Typing in other apps is outside the input scope.
- Hardware changes across blocks are sequential. Refresh after a disconnect
  and review the backup before restoring. Interrupted writes cannot be
  rolled back atomically.

## Verification

| Check | Evidence or next step |
| --- | --- |
| Physical 2.4 GHz reads on Linux | Settings, battery, Default, FN1, FN2, Tap, palette, custom colors and the macro directory were read. The tested macro table was empty. |
| USB and radio protocols | Tests check packet layout, interrupted transfers, duplicate responses, stale snapshots and the order of macro and key writes. See [protocol references](../NOTICE.md). |
| Desktop and CLI | Tests exercise effect selection, renderer limits, audio analysis, file import/export, input scope and saved defaults. The README images use a sample profile. |
| Release archives | [CI](https://github.com/CBoYXD/aula-studio/actions/workflows/ci.yml) runs the native tests, builds both packages and exercises the extracted CLI without hardware. |
| Physical checks still needed | USB reads, repeat modes, nonempty macro memory, hardware writes, actual Windows HID and output audio, and sign-in playback on both systems. |

To contribute an observation, include the version, transport, model identifier
and the specific result. Avoid sharing whole profiles or macro contents.
