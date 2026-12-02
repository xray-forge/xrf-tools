# xrf-app-configs

LTX configuration projects in the XRF desktop application: a project opened as a session over the roots it reads, with
its resolved sections and verification findings, and a directory formatted or verified as a job. Reading, resolution
and checks are `xrf-ltx`, `xrf-dltx` and `xrf-ltx-inspect`.

## Layout

One type to a file, grouped by concern:

- `project/`: the opened project.
  - `ConfigsProjects`: the open configs projects, each held by the tool that opened it.
  - `OpenedConfigsProject`: a project assembled over the shared asset roots and listed, recording what it read so a
    commit can read it again.
  - `ConfigsProject` and `ConfigsProjectDescriptor`: one opened project with what has been resolved from it, and what
    an open answers under the opening's identity.
  - `ConfigsResolvedRoot`: one entry point's resolution and the answers read from it since.
  - `ConfigsDocument`: one config as the authored view renders it.
- `format/`: `ConfigsFormat`, formatting the configs of a set of roots, or checking that they are formatted.
- `request/`: the commands' requests, one to a file.
- `commands/`: one file per command: opening, restoring and closing a project; reading a document, resolved sections
  and a section's scheme; listing findings and resolved sections; verifying, formatting and checking the format of a
  directory.
- `plugin` and `ipc`: `ConfigsPlugin` and its command domain.
- `tests`: formatting committed through the shared roots.

## In the application

`ConfigsPlugin` manages `ConfigsProjects`. An open project is read again on the pool, since an installation's configs
take a while, once a commit moves a config it read. The `configs` domain runs the jobs `configs.verify`,
`configs.format` and `configs.check-format`.

## Checks

Run `cargo test -p xrf-app-configs` from the repository root.
