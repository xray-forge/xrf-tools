# xrf-cli-gamedata

The `gamedata` commands of `xrf-cli`, over assembled gamedata: a game's roots mounted as the engine mounts them. `list`
lists the assets an installation or gamedata tree resolves, each with the container it comes from and, on request, the
lower-priority copies it hides. `verify` runs the selected gamedata checks over a tree. Mounting is `xrf-vfs`'s work and
the checks `xrf-gamedata`'s; this crate owns the arguments, the asset listing and the reports.

## Layout

- `gamedata_group.rs`: `GamedataGroup`, the domain as the binary registers it.
- `list/`: `command.rs`, `report.rs` with its nested shapes, and `AssetLister`, which builds the mount and lists what it
  resolves.
- `verify/`: `command.rs` and `report.rs` with its nested shapes.

## Checks

Run `cargo test -p xrf-cli-gamedata` from the repository root.
