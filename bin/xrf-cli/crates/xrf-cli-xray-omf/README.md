# xrf-cli-xray-omf

The `xray-omf` commands of `xrf-cli`, for OMF motion files.

| Command            | Purpose                                                                               |
| ------------------ | ------------------------------------------------------------------------------------- |
| `info`             | Prints the motions and parts of a file                                                |
| `duplicate-motion` | Copies a motion under a new name                                                      |
| `filter-motions`   | Keeps the matching motions                                                            |
| `rename-motions`   | Renames the motions by a JSON map                                                     |
| `repack`           | Rewrites a file, or with `--verify` checks that files serialize back into equal bytes |

`repack --verify` takes one file or a directory, and checks every OMF file below it.

`xray-omf` reads and writes the format. This crate owns the arguments, the reports and the `repack --verify` check.

## Checks

Run `cargo test -p xrf-cli-xray-omf` from the repository root.
