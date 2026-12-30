# xrf-cli-ltx

The `ltx` commands of `xrf-cli`, for LTX configurations in a directory or a whole game installation.

| Command   | Purpose                                                              |
| --------- | -------------------------------------------------------------------- |
| `list`    | Lists the configs of a project and the role of each                  |
| `find`    | Finds the statements that write, declare or patch a section or field |
| `inspect` | Explains one resolved section and the origin of each value           |
| `format`  | Formats LTX and INI files                                            |
| `verify`  | Checks the configs                                                   |

Only a path directly holding an `fsgame` file is an installation, which is mounted with its archives. `format` rewrites
loose files only and reports the archived configs it declines.

`verify --schemas` checks definition files of the native game instead of configs. It reads every LTX file of the
directory as one set, as the game does, and takes the schemas from another directory. `xrf-definition` and
`xrf-ltx-schema` hold the rules, so the command needs no crate of the game.

`xrf-ltx` parses configs, `xrf-ltx-project` owns the project, its formatter and its checks, and `xrf-ltx-inspect` lists,
searches and resolves sections. This crate owns the arguments, the reports and the opening of a project.

## Checks

Run `cargo test -p xrf-cli-ltx` from the repository root.
