# xrf-cli-dialog

The `dialog` commands of `xrf-cli`, for the dialog XML in a game's configs. They read layered roots, so archived dialogs
are read like loose ones.

| Command   | Purpose                                                                      |
| --------- | ---------------------------------------------------------------------------- |
| `list`    | Lists the dialogs, or those an NPC of one profile offers the actor           |
| `find`    | Finds the dialogs and phrases that name an info portion or a script function |
| `inspect` | Explains one dialog                                                          |
| `info`    | Reads every dialog file and counts what it finds                             |

`info` continues past an unreadable file. It reports each one, and each element the reader does not model, as a warning;
only `--strict` fails on them. `list` and `inspect` show phrase lines in the language given with `--language`.

`xrf-dialog` reads dialogs, `xrf-character` reads character profiles, and `xrf-ltx-project` resolves the `system.ltx`
that lists the dialog files. This crate owns the arguments, the reports and the `info` sweep.

## Checks

Run `cargo test -p xrf-cli-dialog` from the repository root.
