# xrf-cli-xray-level

The `xray-level` commands of `xrf-cli`, for compiled levels and the SDK Level Editor scenes they come from.

| Command     | Purpose                                                                                       |
| ----------- | --------------------------------------------------------------------------------------------- |
| `build`     | Writes a scene into a level directory                                                         |
| `compile`   | Turns that directory into the files the game loads                                            |
| `decompile` | Turns a compiled level back into a scene                                                      |
| `info`      | Prints the contents of a compiled level                                                       |
| `verify`    | Checks that the geometry can be drawn, the AI map walked, and that no restrictor cuts the map |
| `materials` | Tallies the game materials under each render surface                                          |
| `albedo`    | Measures the base textures of lit surfaces against the range real materials span              |

`albedo`, `info`, `materials` and `verify` read one compiled level, loose or archived: a level directory as the input,
or `--root` with `--level` for a level of an installation. `albedo` needs `--root`, and counts outliers without failing.

`xray-level-rawdata` builds and decompiles scenes, `xray-level-compiler` compiles levels, and `xray-level` reads and
verifies them. This crate owns the arguments, the reports, the level selection, the `materials` tally and the `albedo`
survey.

## Checks

Run `cargo test -p xrf-cli-xray-level` from the repository root.
