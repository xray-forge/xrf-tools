# xrf-editor-externs

Script externs in XRF Editor. The plugin opens a scripts project as a session, reads the source that declares an extern,
and writes a manifest of every extern in the project. `xrf-externs` reads the externs.

The extension of the output file decides the format of the manifest.

## In the application

`ExternsPlugin` manages `ExternsProjects` and serves the `externs` domain. It runs no jobs.

## Checks

Run `cargo test -p xrf-editor-externs` from the repository root.
