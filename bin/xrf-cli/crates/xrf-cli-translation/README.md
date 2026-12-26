# xrf-cli-translation

The `translation` commands of `xrf-cli`, for JSON translation sources and the XML string tables the game loads.

| Command      | Purpose                                                                             |
| ------------ | ----------------------------------------------------------------------------------- |
| `parse`      | Imports XML string tables into JSON sources                                         |
| `initialize` | Adds a `null` placeholder to each id for every language without text                |
| `format`     | Normalizes JSON sources                                                             |
| `build`      | Writes the sources into gamedata as string tables                                   |
| `verify`     | Checks that the game loads the built tables as written, and that no text is missing |

A missing translation is a warning, which only `verify --strict` fails on. Text the game would refuse or mangle always
fails the check.

`xrf-translation` reads, writes and checks translations. This crate owns the arguments and the reports.

## Checks

Run `cargo test -p xrf-cli-translation` from the repository root.
