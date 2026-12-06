# xrf-cli-dds

The `dds` commands of `xrf-cli`, over DDS textures: `convert`, `crop`, `info`, `make-bump`. The format work is `xrf-dds`
and `xrf-texture`'s; this crate owns what only the CLI does with them: each command's arguments, its sweeps, checks and
fixes, what it tells a person, and the typed result it deposits for `--json` or `--report`.

## Layout

- `dds_group.rs`: `DdsGroup`, the domain as the binary registers it.
- One folder per command (`convert/`, `crop/`, `info/`, `make_bump/`), holding `command.rs`, its `report.rs` and the
  report's nested shapes.
- `dds_compatibility_report.rs`: one renderer's answer about a format.
- `dds_encode_arguments.rs`: `--mip-filter` and `--quality`.

## Checks

Run `cargo test -p xrf-cli-dds` from the repository root.
