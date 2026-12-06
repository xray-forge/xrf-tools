# xrf-cli-gamemtl

The `gamemtl` commands of `xrf-cli`, over game material libraries (`gamemtl.xr`): `info` prints what a library holds.
Reading the library is `xrf-gamemtl`'s work; this crate owns the argument and the report.

## Layout

- `gamemtl_group.rs`: `GameMtlGroup`, the domain as the binary registers it.
- `info/`: `command.rs` and `report.rs`.
- `gamemtl_file_input.rs`: a `gamemtl.xr` as a command's input, and its opening.

## Checks

Run `cargo test -p xrf-cli-gamemtl` from the repository root.
