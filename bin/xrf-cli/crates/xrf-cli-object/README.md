# xrf-cli-object

The `object` commands of `xrf-cli`, over SDK editable objects (`.object`). `compile` turns an object into the OGF the
engine loads, or into a `.dm` detail model; `decompile` turns an OGF or a `.dm` back into an object with a
`.object.xrf.json` provenance sidecar; `verify` compiles an object in memory and compares it with the OGF it should
stand in for, one check per area the engine reads. Reading objects is `xrf-editable-object`'s work, OGF files
`xrf-ogf`'s, and the conversions and the comparison `xrf-object-rawdata`'s; this crate owns the arguments and the
reports.

## Layout

- `object_group.rs`: `ObjectGroup`, the domain as the binary registers it.
- One directory per command (`compile/`, `decompile/`, `verify/`), each holding `command.rs`; `verify/` also holds
  `report.rs`.

## Checks

Run `cargo test -p xrf-cli-object` from the repository root.
