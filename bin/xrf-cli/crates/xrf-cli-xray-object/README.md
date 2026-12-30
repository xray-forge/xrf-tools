# xrf-cli-xray-object

The `xray-object` commands of `xrf-cli`, for SDK editable objects (`.object`).

| Command     | Purpose                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------ |
| `compile`   | Compiles an object into the OGF the engine loads, or into a `.dm` detail model                         |
| `decompile` | Turns an OGF or a `.dm` back into an object, with a `.object.xrf.json` provenance sidecar              |
| `verify`    | Compiles an object in memory and compares it with a reference OGF, one check per area the engine reads |

`xray-editable-object` reads objects, `xray-ogf` reads OGF files, and `xray-object-rawdata` converts and compares them.
This crate owns the arguments and the reports.

## Checks

Run `cargo test -p xrf-cli-xray-object` from the repository root.
