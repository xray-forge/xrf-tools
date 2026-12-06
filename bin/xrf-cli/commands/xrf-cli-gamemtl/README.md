# xrf-cli-gamemtl

The `gamemtl` commands of `xrf-cli`, over game material libraries (`gamemtl.xr`): `info`. The format work is
`xrf-gamemtl` and `workspace`'s; this crate owns what only the CLI does with them: each command's arguments, its sweeps,
checks and fixes, what it tells a person, and the typed result it deposits for `--json` or `--report`.

## Layout

- `gamemtl_group.rs`: `GameMtlGroup`, the domain as the binary registers it.
- One folder per command (`info/`), holding `command.rs`, its `report.rs` and the report's nested shapes.
- `gamemtl_file_input.rs`: A `gamemtl.xr` as a command's input.

## Checks

Run `cargo test -p xrf-cli-gamemtl` from the repository root.
