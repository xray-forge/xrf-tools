# xrf-cli-spawn

The `spawn` commands of `xrf-cli`, over spawn files: a game's `all.spawn` and a level's spawn list (`level.spawn`).
`build` builds a game spawn from a gamedata root's levels, the same levels always giving the same file, and `info`
prints what a spawn file holds. `pack`, `unpack`, `repack`, `re-unpack` and `verify` are the shared packed-file commands
of `xrf-cli-core`, registered over this crate's format type. Reading and writing spawn files are `xrf-spawn`'s work and
building one `xrf-spawn-builder`'s; this crate owns the arguments and the reports.

## Layout

- `spawn_group.rs`: `SpawnGroup`, the domain as the binary registers it.
- One directory per command of its own (`build/`, `info/`); `info/` holds `command.rs` and `report.rs` with its nested
  shapes, `build/` only `command.rs`.
- `spawn_file_format.rs`: either kind of spawn file as the shared packed-file commands read and write it, the file or
  directory itself telling which kind it is. Unpacking a level's spawn list also reports how many objects it wrote typed
  and how many verbatim.
- `tests` and `fixtures`: the tests of the packed-file commands over both kinds, and the synthetic spawns the command
  tests share.

## Checks

Run `cargo test -p xrf-cli-spawn` from the repository root.
