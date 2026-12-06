# xrf-cli-spawn

The `spawn` commands of `xrf-cli`, over spawn files (a game's `all.spawn` and a level's spawn list): `build`, `info`,
`pack`, `unpack`, `repack`, `re-unpack`, `verify`. The format work is `xrf-spawn` and `xrf-spawn-builder`'s; this crate
owns what only the CLI does with them: each command's arguments, its sweeps, checks and fixes, what it tells a person,
and the typed result it deposits for `--json` or `--report`. The packed-file commands are `xrf-cli-core`'s, registered
over this crate's format type as `xrf-cli-particle` registers its own.

## Layout

- `spawn_group.rs`: `SpawnGroup`, the domain as the binary registers it.
- One folder per command (`build/`, `info/`), holding `command.rs`, its `report.rs` and the report's nested shapes.
- `spawn_file_format.rs`: either kind of `.spawn` as the shared packed-file commands read, verify, unpack and pack it,
  its file or its folder telling which kind it is.
- `tests` and `fixtures`: the synthetic files the command tests share.

## Checks

Run `cargo test -p xrf-cli-spawn` from the repository root.
