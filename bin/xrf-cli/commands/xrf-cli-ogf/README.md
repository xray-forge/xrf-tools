# xrf-cli-ogf

The `ogf` commands of `xrf-cli`, over OGF models: `fix`, `info`, `patch-motion-refs`, `patch-texture-refs`, `verify`.
The format work is `xrf-dds`, `xrf-ogf` and `xrf-visual`'s; this crate owns what only the CLI does with them: each
command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json`
or `--report`.

## Layout

- `ogf_group.rs`: `OgfGroup`, the domain as the binary registers it.
- One folder per command (`fix/`, `info/`, `patch_motion_refs/`, `patch_texture_refs/`, `verify/`), holding
  `command.rs`, its `report.rs` and the report's nested shapes.

## Checks

Run `cargo test -p xrf-cli-ogf` from the repository root.
