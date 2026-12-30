# xrf-cli-xray-gamedata

The `xray-gamedata` commands of `xrf-cli`, for whole gamedata trees and installations, mounted as the engine mounts
them.

| Command     | Purpose                                                                            |
| ----------- | ---------------------------------------------------------------------------------- |
| `list`      | Lists the resolved assets with their containers and, on request, the hidden copies |
| `verify`    | Runs the selected gamedata checks                                                  |
| `decompile` | Turns gamedata into rawdata                                                        |
| `compile`   | Builds rawdata back into gamedata                                                  |
| `compare`   | Compares one gamedata with another                                                 |

`xrf-vfs` mounts the roots, `xray-gamedata` owns the checks, and `xray-asset-pipeline` decompiles, compiles and
compares. This crate owns the arguments, the asset listing and the reports.

## Checks

Run `cargo test -p xrf-cli-xray-gamedata` from the repository root.
