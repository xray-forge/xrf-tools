# xrf-editor-externs

Script externs in XRF Editor: a scripts project opened as a session, each extern's source read back,
and a manifest of them written. Reading the externs is `xrf-externs`; this crate holds the project open and answers the
page.

## Layout

- `project/`: `ExternsProjects`, the open externs projects, each held by the tool that opened it.
- `commands/`: opening, restoring and closing a project; reading the source an extern is declared in; and writing a
  manifest of every extern a project holds, in the format the output file's extension names.
- `plugin` and `ipc`: `ExternsPlugin` and its command domain.

## In the application

`ExternsPlugin` manages `ExternsProjects` and answers the `externs` domain. It runs no jobs.

## Checks

Run `cargo test -p xrf-editor-externs` from the repository root.
