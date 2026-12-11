# xrf-cli-level

The `level` commands of `xrf-cli`, over compiled levels and the SDK Level Editor scenes they come from. `build` writes a
scene into a level directory, `compile` turns that directory into the files the game loads, and `decompile` turns a
compiled level back into a scene. `info` prints what a compiled level holds, `verify` checks that its geometry can be
drawn and its AI map walked, `materials` tallies the game materials under each render surface, and `albedo` measures the
base textures of its lit surfaces against the range real materials span.

Building and decompiling scenes are `xrf-level-rawdata`'s work, compiling `xrf-level-compiler`'s, and reading and
verifying a compiled level `xrf-level`'s, with `xrf-gamemtl`, `xrf-ogf`, `xrf-dds`, `xrf-texture` and `xrf-material` for
what the reports name and measure. This crate owns the arguments, the reports, the level selection, the `materials`
tally and the `albedo` survey. `albedo` is a report rather than a check: outliers are counted, never failed.

## Layout

- `level_group.rs`: `LevelGroup`, the domain as the binary registers it.
- One directory per command (`albedo/`, `build/`, `compile/`, `decompile/`, `info/`, `materials/`, `verify/`), each
  holding `command.rs` and, where the command defines its own result, `report.rs` with its nested shapes. `albedo/`
  also holds the survey and its per-texture outcome.
- `level_selection.rs`: how `albedo`, `info`, `materials` and `verify` name one compiled level: a level directory as the
  input, or `--root` with `--level` for one of an installation's.
- `level_assets.rs`: where the selected level's files come from, so a command reads the same level loose or archived.
- `tests`: the level selection and `albedo` tests.

## Features

- `gpu`: lets `level compile --backend gpu` trace the light, details and AI map rays with GPU ray queries. The binary
  turns it on by default.

## Checks

Run `cargo test -p xrf-cli-level` from the repository root.
