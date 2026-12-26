# xrf-editor-dialogs

Dialog projects in XRF Editor. The plugin opens the dialogs under a set of roots as a session and reads each one with
its phrases in a chosen language. `xrf-dialog` reads the format.

## Behaviour

- Opening a project reads and describes every dialog once, so restoring it is cheap.
- `detect_mode` finds the layout of a set of roots, which the open form preselects.
- `get_dialog` returns one dialog with every phrase it declares.

## In the application

`DialogsPlugin` manages `DialogProjects` and serves the `dialogs` domain. It runs no jobs.

## Checks

Run `cargo test -p xrf-editor-dialogs` from the repository root.
