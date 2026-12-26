# xrf-cli-archive

The `archive` commands of `xrf-cli`, for X-Ray archive volumes (`.db`, `.xdb`, `.xrfdb`).

| Command      | Purpose                                                   |
| ------------ | --------------------------------------------------------- |
| `extract`    | Extracts one file or directory                            |
| `find`       | Finds entries by name                                     |
| `info`       | Prints the format, volumes and totals of a volume set     |
| `list`       | Lists the entries                                         |
| `pack`       | Packs a directory into volumes                            |
| `pack-patch` | Packs what a gamedata tree changes about an installation  |
| `unpack`     | Unpacks every entry into a directory                      |
| `verify`     | Reads every payload back and reports the ones that do not |

`verify` reads payloads in parallel and judges them in the set's order. It also reports each engine path the set holds
more than once, which does not fail the check.

`xrf-archive` reads volume sets and `xrf-archive-pack` writes them. This crate owns the arguments, the reports and the
`verify` sweep.

## Checks

Run `cargo test -p xrf-cli-archive` from the repository root.
