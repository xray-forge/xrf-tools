# xrf-cli-omf

The `omf` commands of `xrf-cli`, over OMF motion files: `info` prints what a file holds; `duplicate-motion`,
`filter-motions` and `rename-motions` copy, keep or rename its motions; and `repack` rewrites a file or, with
`--verify`, checks that every OMF file under a path serializes back into the bytes it was read from. Reading and writing
the format are `xrf-omf`'s work; this crate owns the arguments, the reports and the `repack --verify` round trip.

## Layout

- `omf_group.rs`: `OmfGroup`, the domain as the binary registers it.
- One directory per command (`duplicate_motion/`, `filter_motions/`, `info/`, `rename_motions/`, `repack/`), each
  holding `command.rs` and `report.rs` with its nested shapes. `repack/` also holds each file's outcome and the run's
  statistics.

## Checks

Run `cargo test -p xrf-cli-omf` from the repository root.
