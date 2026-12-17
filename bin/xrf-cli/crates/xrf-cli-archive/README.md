# xrf-cli-archive

The `archive` commands of `xrf-cli`, over X-Ray archive volumes (`.db`, `.xdb`, `.xrfdb`): `extract`, `find`, `info`,
`list`, `pack`, `pack-patch`, `unpack` and `verify`. Reading a volume set is `xrf-archive`'s work and writing one
`xrf-archive-pack`'s; this crate owns the arguments, the reports, and the `verify` sweep, which reads every payload back
in parallel, judges the outcomes in the set's order and reports each engine path the set holds more than once.

## Layout

- `archive_group.rs`: `ArchiveGroup`, the domain as the binary registers it.
- One directory per command (`extract/`, `find/`, `info/`, `list/`, `pack/`, `pack_patch/`, `unpack/`, `verify/`), each
  holding `command.rs` and, where the command defines its own result, `report.rs` with its nested shapes. `list/` also
  holds the entry selection and the shared-payload index that `find` borrows.
- `archive_volume_arguments.rs`: the volume flags `archive pack` and `archive pack-patch` share (destination, name,
  header, storage, volume size, `.xdb` or `.xrfdb`, and `--force`), declared and read in one place so the two cannot
  drift.
- `archive_volume_request.rs`: the volumes a pack or a patch was asked to write, read from those flags.

## Checks

Run `cargo test -p xrf-cli-archive` from the repository root.
