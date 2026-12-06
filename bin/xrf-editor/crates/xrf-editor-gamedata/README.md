# xrf-editor-gamedata

Gamedata project verification in XRF Editor, run as a job. The checks are `xrf-gamedata`; this crate
runs the selected ones and reports their verdicts to the page.

## Layout

- `verify/`: verification results.
  - `GamedataVerifySummary`: a whole verification's result for the page.
  - `GamedataCheckSummary`: one check's verdict for the page.
- `request/`: `GamedataVerifyRequest`, what a verification was asked to do.
- `commands/`: `verify_project`, running the selected checks over a project, one verification at a time.
- `plugin` and `ipc`: `GamedataPlugin` and its command domain.

## In the application

`GamedataPlugin` holds no state. The `gamedata` domain runs the job `gamedata.verify`.

## Checks

Run `cargo test -p xrf-editor-gamedata` from the repository root.
