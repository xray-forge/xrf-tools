# xrf-cli-ltx

The `ltx` commands of `xrf-cli`, over LTX configurations: `find`, `format`, `inspect`, `list`, `verify`. The format work
is `xrf-ltx`, `xrf-ltx-inspect` and `xrf-ltx-project`'s; this crate owns what only the CLI does with them: each
command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json`
or `--report`.

## Layout

- `ltx_group.rs`: `LtxGroup`, the domain as the binary registers it.
- One folder per command (`find/`, `format/`, `inspect/`, `list/`, `verify/`), holding `command.rs`, its `report.rs` and
  the report's nested shapes.
- `ltx_installation.rs`: how every LTX command tells a game installation from a folder of configs, and mounts one.
- `ltx_project_opening.rs`: opens the LTX project a command was pointed at, directory or installation.

## Checks

Run `cargo test -p xrf-cli-ltx` from the repository root.
