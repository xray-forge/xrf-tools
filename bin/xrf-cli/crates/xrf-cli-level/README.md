# xrf-cli-level

The `level` commands of `xrf-cli`. They need a GPU but no display.

| Command      | Writes                                                    |
| ------------ | --------------------------------------------------------- |
| `render-map` | A PNG of one level seen from above, transparent around it |

The map covers the area that the level's `level.ltx` places its map on, and takes the name of that map, so it fits where
the game's own map does. `--area`, `--rect`, `--bottom` and `--top` choose another part of the level. `--dry-run` prints
the map's size and file without drawing it.

`xrf-level-map-renderer` opens the level, plans the map and draws it through a renderer with no window
(`xrf-renderer-offscreen`). This crate owns the arguments, the written file and the report.

## Checks

Run `cargo test -p xrf-cli-level` from the repository root.
