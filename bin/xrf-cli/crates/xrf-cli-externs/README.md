# xrf-cli-externs

The `externs` command of `xrf-cli`. `export` reads a tree of TypeScript extern declarations and writes them as a JSON,
XML or HTML artifact. With `--check` it verifies that an existing artifact still describes the declarations.

The check reports malformed declarations and a stale artifact as findings. Only an input that cannot be read is an
execution failure.

`xrf-externs` parses the declarations and writes the artifact. This crate owns the arguments, the reports and the
verdict of `--check`.

## Checks

Run `cargo test -p xrf-cli-externs` from the repository root.
