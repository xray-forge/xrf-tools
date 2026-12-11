# xrf-cli-sprite

The `sprite` commands of `xrf-cli`, over sprite sheets. The inventory equipment sprite places each item's icon by the
grid rectangle its config section declares: `pack-equipment` and `unpack-equipment` assemble it from separate icon files
and split it back, and `verify-equipment` reports sections whose rectangles overlap, which packing alone does not catch.
`pack-description` and `unpack-description` do the same for the sprites a texture description XML declares. Sheet
layout and the overlap check are `xrf-sprite`'s work, the textures `xrf-dds`'s, and the configs `xrf-ltx`'s; this crate
owns the arguments and the reports.

## Layout

- `sprite_group.rs`: `SpriteGroup`, the domain as the binary registers it.
- One directory per command (`pack_description/`, `pack_equipment/`, `unpack_description/`, `unpack_equipment/`,
  `verify_equipment/`), each holding `command.rs` and, where the command defines its own result, `report.rs` with its
  nested shapes.

## Checks

Run `cargo test -p xrf-cli-sprite` from the repository root.
