# xrf-cli-gamedata

The `gamedata` commands of `xrf-cli`, over assembled gamedata (a game's roots mounted as the engine mounts them):
`list`, `verify`. The format work is `xrf-engine-target` and `xrf-gamedata`'s; this crate owns what only the CLI does
with them: each command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it
deposits for `--json` or `--report`.

## Layout

- `gamedata_group.rs`: `GamedataGroup`, the domain as the binary registers it.
- One folder per command (`list/`, `verify/`), holding `command.rs`, its `report.rs` and the report's nested shapes.

## Checks

Run `cargo test -p xrf-cli-gamedata` from the repository root.
