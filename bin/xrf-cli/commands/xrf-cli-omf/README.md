# xrf-cli-omf

The `omf` commands of `xrf-cli`, over OMF motion banks: `duplicate-motion`, `filter-motions`, `info`, `rename-motions`,
`repack`. The format work is `xrf-omf` and `workspace`'s; this crate owns what only the CLI does with them: each
command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result it deposits for `--json`
or `--report`.

## Layout

- `omf_group.rs`: `OmfGroup`, the domain as the binary registers it.
- One folder per command (`duplicate_motion/`, `filter_motions/`, `info/`, `rename_motions/`, `repack/`), holding
  `command.rs`, its `report.rs` and the report's nested shapes.

## Checks

Run `cargo test -p xrf-cli-omf` from the repository root.
