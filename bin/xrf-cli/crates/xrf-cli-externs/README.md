# xrf-cli-externs

The `externs` commands of `xrf-cli`: `export` reads a tree of TypeScript extern declarations and writes them as a JSON,
XML or HTML artifact, or with `--check` verifies an existing artifact still describes them. Parsing the declarations and
writing the artifact are `xrf-externs`'s work; this crate owns the arguments, the reports, and the `--check` verdict,
which counts unparsable declarations and a stale artifact as findings and only an unreadable input as a failure.

## Layout

- `externs_group.rs`: `ExternsGroup`, the domain as the binary registers it.
- `export/`: `command.rs`, `report.rs` for a write, and `externs_check_report.rs` for a check.

## Checks

Run `cargo test -p xrf-cli-externs` from the repository root.
