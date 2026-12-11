# xrf-editor-gamedata

Gamedata projects in XRF Editor: their verification, and their round trip through rawdata, each run as a job. The checks
are `xrf-gamedata` and the round trip is `xrf-asset-pipeline`; this crate runs them as `xrf-cli gamedata` does and
reports what they found to the page.

## Layout

- `verify/`: verification results.
  - `GamedataVerifySummary`: a whole verification's result for the page.
  - `GamedataCheckSummary`: one check's verdict for the page.
- `round_trip/`: decompile and compile results.
  - `GamedataDecompileSummary`: how a decompile ended, with what it wrote.
  - `GamedataCompileSummary`: how a compile ended, with what it wrote.
- `request/`: what a verification, a decompile and a compile were asked to do.
- `commands/`: `verify_project`, `decompile` and `compile`, one run of each kind at a time; `survey`, how a rawdata tree
  stands against the gamedata compiled from it, writing nothing.
- `plugin` and `ipc`: `GamedataPlugin` and its command domain.

## In the application

`GamedataPlugin` holds no state. The `gamedata` domain runs the jobs `gamedata.verify`, `gamedata.decompile` and
`gamedata.compile`. A compile's levels trace with the application's `CompilerLibraries`.

## Checks

Run `cargo test -p xrf-editor-gamedata` from the repository root.
