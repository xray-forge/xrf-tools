# xrf-cli-sprite

The `sprite` commands of `xrf-cli`, over sprite sheets (the inventory equipment and their descriptions):
`pack-description`, `pack-equipment`, `unpack-description`, `unpack-equipment`, `verify-equipment`. The format work is
`xrf-dds`, `xrf-ltx`, `xrf-sprite` and `workspace`'s; this crate owns what only the CLI does with them: each command's
arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json` or
`--report`.

## Layout

- `sprite_group.rs`: `SpriteGroup`, the domain as the binary registers it.
- One folder per command (`pack_description/`, `pack_equipment/`, `unpack_description/`, `unpack_equipment/`,
  `verify_equipment/`), holding `command.rs`, its `report.rs` and the report's nested shapes.

## Checks

Run `cargo test -p xrf-cli-sprite` from the repository root.
