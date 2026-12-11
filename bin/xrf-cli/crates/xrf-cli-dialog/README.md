# xrf-cli-dialog

The `dialog` commands of `xrf-cli`, over the dialog XML a game's configs hold, read through layered roots so an
installation's archives answer as readily as a loose tree. `list` lists the dialogs, or those an NPC of one profile
offers the actor; `find` finds every dialog and phrase naming an info portion or script function; `inspect` explains one
dialog; and `info` sweeps every dialog file and tallies what it read. Reading dialogs is `xrf-dialog`'s work, character
profiles `xrf-character`'s, and the `system.ltx` a project is opened from `xrf-ltx-project`'s. This crate owns the
arguments, the reports, and the `info` sweep: it keeps going past an unreadable file and reports each one, and each
schema the reader does not model, as a warning that only `--strict` fails.

## Layout

- `dialog_group.rs`: `DialogGroup`, the domain as the binary registers it.
- One directory per command (`find/`, `info/`, `inspect/`, `list/`), each holding `command.rs` and `report.rs` with its
  nested shapes. `info/` also holds the sweep, its result and its statistics.
- `dialog_project_opening.rs`: how every dialog command opens its project: the roots and prefix it reads, and
  `--language`, the language phrase lines are shown in.
- `fixtures`: the synthetic files the command tests share.

## Checks

Run `cargo test -p xrf-cli-dialog` from the repository root.
