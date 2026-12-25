# xrf-cli-gamedata

The `gamedata` commands of `xrf-cli`, over whole gamedata: a game's roots mounted as the engine mounts them. `list`
lists the assets an installation or gamedata tree resolves, each with the container it comes from and, on request, the
lower-priority copies it hides. `verify` runs the selected gamedata checks over a tree. `decompile` turns a
gamedata into rawdata, `compile` builds it back, and `compare` holds one gamedata to another. `import-definitions`
writes the native game's definition files from a tree's X-Ray configs. Mounting is `xrf-vfs`'s work, the checks
`xrf-gamedata`'s, the round trip `xrf-asset-pipeline`'s and the import `xrf-definition-import`'s; this crate owns the
arguments, the asset listing and the reports.

## Layout

- `gamedata_group.rs`: `GamedataGroup`, the domain as the binary registers it.
- `list/`: `command.rs`, `report.rs` with its nested shapes, and `AssetLister`, which builds the mount and lists what it
  resolves.
- `verify/`: `command.rs` and `report.rs` with its nested shapes.
- `decompile/`, `compile/`, `compare/`: one `command.rs` each, their reports being the pipeline's results. They share
  `AssetPatternArgument` and `FindingsPrinter`.
- `import_definitions/`: `command.rs`, its report being the import itself.

## Checks

Run `cargo test -p xrf-cli-gamedata` from the repository root.
