# xrf-cli-externs

The `externs` commands of `xrf-cli`, over the script externs the engine declares: `export`. The format work is
`xrf-export`'s; this crate owns what only the CLI does with them: each command's arguments, its sweeps, checks and
fixes, what it tells a person, and the typed result it deposits for `--json` or `--report`.

## Layout

- `externs_group.rs`: `ExternsGroup`, the domain as the binary registers it.
- One folder per command (`export/`), holding `command.rs`, its `report.rs` and the report's nested shapes.

## Checks

Run `cargo test -p xrf-cli-externs` from the repository root.
