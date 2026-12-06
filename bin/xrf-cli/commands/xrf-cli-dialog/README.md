# xrf-cli-dialog

The `dialog` commands of `xrf-cli`, over dialogs as the engine loads them from its dialog files: `find`, `info`,
`inspect`, `list`. The format work is `xrf-character`, `xrf-dialog` and `xrf-ltx-project`'s; this crate owns what only
the CLI does with them: each command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed
result it deposits for `--json` or `--report`.

## Layout

- `dialog_group.rs`: `DialogGroup`, the domain as the binary registers it.
- One folder per command (`find/`, `info/`, `inspect/`, `list/`), holding `command.rs`, its `report.rs` and the report's
  nested shapes.
- `dialog_project_opening.rs`: what opening a dialog project takes, and the opening itself.
- `fixtures`: the synthetic files the command tests share.

## Checks

Run `cargo test -p xrf-cli-dialog` from the repository root.
