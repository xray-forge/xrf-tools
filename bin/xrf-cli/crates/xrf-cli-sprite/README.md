# xrf-cli-sprite

The `sprite` commands of `xrf-cli`, for sprite sheets.

| Command              | Purpose                                                          |
| -------------------- | ---------------------------------------------------------------- |
| `pack-equipment`     | Assembles the inventory equipment sheet from separate icon files |
| `unpack-equipment`   | Splits that sheet into icon files                                |
| `verify-equipment`   | Reports sections whose icon rectangles overlap                   |
| `pack-description`   | Assembles the sprites that a texture description XML declares    |
| `unpack-description` | Splits those sprites into files                                  |

The equipment sheet places each icon by the grid rectangle its config section declares. Packing does not catch
every overlap, so run `verify-equipment` before moving or widening an icon.

`xrf-sprite` lays out sheets and finds overlaps, `xrf-dds` reads and writes textures, and `xrf-ltx` reads the configs.
This crate owns the arguments and the reports.

## Checks

Run `cargo test -p xrf-cli-sprite` from the repository root.
