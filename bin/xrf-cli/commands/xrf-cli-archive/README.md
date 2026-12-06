# xrf-cli-archive

The `archive` commands of `xrf-cli`, over X-Ray archives (`.db`, `.xdb`): `extract`, `find`, `info`, `list`, `pack`,
`pack-patch`, `unpack`, `verify`. The format work is `xrf-archive` and `xrf-pack`'s; this crate owns what only the CLI
does with them: each command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it
deposits for `--json` or `--report`.

## Layout

- `archive_group.rs`: `ArchiveGroup`, the domain as the binary registers it.
- One folder per command (`extract/`, `find/`, `info/`, `list/`, `pack/`, `pack_patch/`, `unpack/`, `verify/`), holding
  `command.rs`, its `report.rs` and the report's nested shapes.
- `archive_volume_arguments.rs`: the volume flags `archive pack` and `archive pack-patch` share, declared and read in
  one place so the two cannot drift.
- `archive_volume_request.rs`: the volumes a pack or a patch was asked to write.

## Checks

Run `cargo test -p xrf-cli-archive` from the repository root.
