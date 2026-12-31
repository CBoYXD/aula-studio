# Notices

Independent configurator for AULA F75. Not affiliated with or endorsed by AULA.
The [MIT license](LICENSE) covers the original Aula Studio code and app icon.

## Brand and artwork

AULA and F75 identify the brand and keyboard this app supports. All trademarks
remain the property of their respective owners. The project license grants
no trademark rights. The [keyboard icon](assets/aula-studio.svg) was designed
for this project. The PNG, Windows icon and screenshots use the same design.

## Protocol and design references

- [AULA F75 Linux](https://github.com/daschinmoy21/aula-f75-linux) inspired
  the project. Its code and bundled software are not included.
- [aula-f75](https://github.com/lukatasev/aula-f75) documents the command
  line approach, lighting and receiver transport. See its
  [MIT notice](licenses/aula-f75-MIT.txt).
- The [macro layout notes](https://github.com/cloudglides/aula-f75-linux/blob/main/docs/MACRO-PROTOCOL-NOTES.md)
  and [per-key and receiver notes](https://github.com/cloudglides/aula-f75-linux/blob/main/docs/PERKEY-AND-DONGLE-NOTES.md)
  informed the hardware formats. See the [MIT notice](licenses/f75-protocol-MIT.txt).
- [F75 Studio protocol notes](https://github.com/trenbolone1122/aula-f75-linux/blob/main/docs/PROTOCOL.md)
  describe the wireless and wired packet formats.
- The [AULA F75 driver](https://www.aulastar.com/keyboard/) and the
  [F75 manual](https://www.aulastar.com/uploads/soft/20241113/1-241113162Z3364.pdf)
  were used to compare hardware features. No vendor driver, firmware, GUI
  resources or installer are bundled.

## Dependencies

Keep [the dependency notices](licenses/THIRD_PARTY.txt) and
[the supplemental notices](licenses/SUPPLEMENTAL-NOTICES.txt) together.
The supplemental file includes original MIT notices and license terms for
the bundled egui fonts and the native HIDAPI library in Linux builds.
The generated file preserves the original Plasma protocol template. The
supplement includes its crate-level copyright notice. Cargo.lock records
the dependency versions.

To read the licenses offline, open **Device → Licenses** or run
`aula licenses`. Both release archives include this file, LICENSE and
the complete `licenses/` directory.
