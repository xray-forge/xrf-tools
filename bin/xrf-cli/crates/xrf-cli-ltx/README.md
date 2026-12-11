# xrf-cli-ltx

The `ltx` commands of `xrf-cli`, over LTX configurations, read from a directory of configs or a whole game installation.
`list` lists the configs a project holds and the role each plays, `find` finds where a section or field is written,
declared or patched, `inspect` explains one resolved section and where each value comes from, `format` formats LTX and
INI files, and `verify` checks them. Parsing is `xrf-ltx`'s work; the project, its formatter and its checks are
`xrf-ltx-project`'s; and the inventory, search and section resolution behind `list`, `find` and `inspect` are
`xrf-ltx-inspect`'s. This crate owns the arguments, the reports and how a project is opened.

## Layout

- `ltx_group.rs`: `LtxGroup`, the domain as the binary registers it.
- One directory per command (`find/`, `format/`, `inspect/`, `list/`, `verify/`), each holding `command.rs` and, where
  the command defines its own result, `report.rs` with its nested shapes. `format/` also holds the selection of files a
  run formats and those it declines.
- `ltx_installation.rs`: how every LTX command tells a game installation from a directory of configs: only a path
  directly holding an `fsgame` file is an installation, mounted with its archives.
- `ltx_project_opening.rs`: opens the project a command was pointed at, so the reading commands and `ltx verify` agree
  on which files a tree holds, archived configs included.

## Checks

Run `cargo test -p xrf-cli-ltx` from the repository root.
