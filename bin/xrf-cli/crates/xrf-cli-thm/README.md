# xrf-cli-thm

The `thm` commands of `xrf-cli`, over THM texture descriptors. `info` prints every field of a descriptor by the SDK's
own names, `write` writes a complete descriptor for a DDS file at the SDK's new-file defaults, `set-field` sets named
fields in place and leaves every other byte as it was, `patch-bump` repoints a descriptor's bump texture, and
`bump-alignment` reports whether each texture's bump belongs to its diffuse. Reading and writing descriptors are
`xrf-thm`'s work, decoding textures `xrf-dds`'s, pairing a texture with its bump as the renderer does `xrf-material`'s,
and measuring how closely a bump's slopes follow its diffuse's edges `xrf-texture`'s. This crate owns the arguments, the
reports and the `bump-alignment` survey, which finds every texture set a root's descriptors declare a bump for and
measures each. It is a report rather than a check: mismatches are counted, never failed.

## Layout

- `thm_group.rs`: `ThmGroup`, the domain as the binary registers it.
- One directory per command (`bump_alignment/`, `info/`, `patch_bump/`, `set_field/`, `write/`), each holding
  `command.rs` and `report.rs` with its nested shapes. `bump_alignment/` also holds the survey and the outcome for each
  texture set.
- `thm_field_arguments.rs`: the descriptor fields `thm write` and `thm set-field` take, one named flag each, declared
  and read once; every choice is declared to clap, so a misspelt value is a usage error.
- `tests`: the `bump-alignment` tests, and the synthetic THM files the command tests share.

## Checks

Run `cargo test -p xrf-cli-thm` from the repository root.
