# xrf-editor-xray-spawn

`all.spawn` files in XRF Editor. The plugin opens a spawn as a session, reads it chunk by chunk and saves it, and runs
packing, unpacking and building a game spawn as jobs. `xray-spawn` reads the format and `xray-spawn-builder` builds it.

## Behaviour

- Opening or restoring a spawn returns its path and header. The page requests each large chunk separately.
- A spawn is saved packed or as a directory of unpacked chunks.
- Packing and unpacking share one lane, so one conversion runs at a time. A conversion can be cancelled only before it
  starts writing.
- Saves and conversions refuse an existing output, compared in any letter case, unless forced.
- A game spawn is built from a game's levels as `xrf-cli xray-spawn build` builds it. One build runs at a time and can
  be cancelled between stages until it writes.

## In the application

`XraySpawnPlugin` manages `SpawnFiles`. The `xray-spawn` domain runs the jobs `xray-spawn.build`, `xray-spawn.pack` and
`xray-spawn.unpack`.

## Checks

Run `cargo test -p xrf-editor-xray-spawn` from the repository root.
