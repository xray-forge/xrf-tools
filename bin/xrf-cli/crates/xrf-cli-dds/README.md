# xrf-cli-dds

The `dds` commands of `xrf-cli`, over DDS textures: `convert` re-encodes a texture with its mip chain rebuilt, `crop`
cuts a region into a new file, `info` prints what a file holds, and `make-bump` generates the `_bump` and `_bump#` pair
from a height map. Decoding and encoding are `xrf-dds`'s work, cropping and bump generation `xrf-texture`'s; this crate
owns the arguments and the reports.

## Layout

- `dds_group.rs`: `DdsGroup`, the domain as the binary registers it.
- One directory per command (`convert/`, `crop/`, `info/`, `make_bump/`), each holding `command.rs` and `report.rs` with
  its nested shapes.
- `dds_compatibility_report.rs`: whether each renderer supports, refuses or has not been checked against a written
  format, as `convert` and `make-bump` report it.
- `dds_encode_arguments.rs`: `--mip-filter` and `--quality`, the encoder settings both writing commands take.

## Checks

Run `cargo test -p xrf-cli-dds` from the repository root.
