# xrf-cli-object

The `object` commands of `xrf-cli`, over SDK editable objects (`.object`): `compile`, `decompile`, `verify`. The format
work is `xrf-editable-object`, `xrf-ogf` and `xrf-rawdata`'s; this crate owns what only the CLI does with them: each
command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json`
or `--report`.

## Layout

- `object_group.rs`: `ObjectGroup`, the domain as the binary registers it.
- One folder per command (`compile/`, `decompile/`, `verify/`), holding `command.rs`, its `report.rs` and the report's
  nested shapes.

## Checks

Run `cargo test -p xrf-cli-object` from the repository root.
