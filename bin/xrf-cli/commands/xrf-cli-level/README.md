# xrf-cli-level

The `level` commands of `xrf-cli`, over compiled levels: `albedo`, `build`, `compile`, `decompile`, `info`, `materials`,
`verify`. The format work is `xrf-dds`, `xrf-gamemtl`, `xrf-level`, `xrf-level-compiler`, `xrf-material`, `xrf-ogf`,
`xrf-rawdata` and `xrf-texture`'s; this crate owns what only the CLI does with them: each command's arguments, its
sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json` or `--report`.

## Layout

- `level_group.rs`: `LevelGroup`, the domain as the binary registers it.
- One folder per command (`albedo/`, `build/`, `compile/`, `decompile/`, `info/`, `materials/`, `verify/`), holding
  `command.rs`, its `report.rs` and the report's nested shapes.
- `level_assets.rs`: where one compiled level's files come from, so a command reads the same level loose or archived.
- `level_selection.rs`: the arguments that name one compiled level, shared by every command in the domain.
- `tests`: the tests reaching across several commands.

## Checks

Run `cargo test -p xrf-cli-level` from the repository root.
