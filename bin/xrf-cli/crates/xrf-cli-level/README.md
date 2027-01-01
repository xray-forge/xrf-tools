# xrf-cli-level

The `level` commands of `xrf-cli`. They need a GPU but no display.

| Command      | Writes                                                                         |
| ------------ | ------------------------------------------------------------------------------ |
| `render-map` | A map of each level seen from above, as PNG, DDS or TGA, transparent around it |

A map covers the area that the level's `level.ltx` places its map on, and takes the name of that map, so it fits where
the game's own map does. `--area`, `--rect`, `--bottom` and `--top` choose another part of the level. `--dry-run` prints
each map's size and files without drawing it.

`--annotate` marks kinds of the level's objects, in an SVG beside the map or, with `--annotations over`, in the map.

The names of the levels, the areas of their own maps and their files are checked before any is drawn. The weather, the
heights and the area of the whole geometry are known only once a level is opened, so they are checked for each. One
renderer draws the levels one after another, each released before the next. A level that fails leaves the others to be
drawn, but a failure of the renderer ends the run; either way the command exits with 1.

`xrf-level-map-renderer` opens the level, plans the map and draws it through a renderer with no window
(`xrf-renderer-offscreen`). This crate owns the arguments, the written files and the report.

## Checks

Run `cargo test -p xrf-cli-level` from the repository root.
