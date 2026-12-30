# xrf-editor-xray-gamedata

Gamedata projects in XRF Editor. The plugin verifies a gamedata, decompiles it into rawdata and compiles it back, each
as a job, as `xrf-cli xray-gamedata` does. `xray-gamedata` provides the checks and `xray-asset-pipeline` the
conversions.

## Behaviour

- One run of each kind goes at a time, and all of them can be cancelled. A compile can be cancelled until it writes.
- Each run returns a summary: the verdict of every check, or the files a decompile or a compile wrote.
- `survey` compares a rawdata tree with the gamedata compiled from it and writes nothing.

## In the application

`XrayGamedataPlugin` holds no state. The `xray-gamedata` domain runs the jobs `xray-gamedata.verify`,
`xray-gamedata.decompile` and `xray-gamedata.compile`. A compile traces the light of its levels with the application's
`CompilerLibraries`.

## Checks

Run `cargo test -p xrf-editor-xray-gamedata` from the repository root.
