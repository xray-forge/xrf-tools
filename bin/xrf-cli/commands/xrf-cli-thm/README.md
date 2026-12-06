# xrf-cli-thm

The `thm` commands of `xrf-cli`, over THM texture metadata: `bump-alignment`, `info`, `patch-bump`, `set-field`,
`write`. The format work is `xrf-dds`, `xrf-material`, `xrf-texture` and `xrf-thm`'s; this crate owns what only the CLI
does with them: each command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it
deposits for `--json` or `--report`.

## Layout

- `thm_group.rs`: `ThmGroup`, the domain as the binary registers it.
- One folder per command (`bump_alignment/`, `info/`, `patch_bump/`, `set_field/`, `write/`), holding `command.rs`, its
  `report.rs` and the report's nested shapes.
- `thm_field_arguments.rs`: the descriptor fields `thm write` and `thm set-field` take, one named flag each, declared
  and read once.
- `tests`: the tests reaching across several commands.

## Checks

Run `cargo test -p xrf-cli-thm` from the repository root.
