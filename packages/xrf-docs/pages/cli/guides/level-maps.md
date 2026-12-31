# Draw a map of a level

[`level render-map`](/cli/level/render-map) draws a compiled level from above, like the map in the PDA. It needs a
graphics card, but opens no window.

## Draw the whole map

```powershell
xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./maps
```

The first path is the `gamedata` that has the level. For an installed game, name its directory and leave out `--source`.
If the level is not there, the command lists those it found.

The map is a PNG with north at the top. It covers the area that the game shows, `bound_rect` in the `level.ltx` of the
level, and takes the name of the game's own map, such as `map_zaton.png`. Where the level has nothing, it is
transparent.

If the file exists, the command stops. `--force` replaces it. To see the size and the name of the map first, add
[`--dry-run`](/cli/level/render-map#dry-run).

## Change what it covers

| To                            | Use                                                                                       |
| ----------------------------- | ----------------------------------------------------------------------------------------- |
| Get a larger picture          | [`--size`](/cli/level/render-map#size), the pixels of the longer side, 2048 by default    |
| Draw everything the level has | `--area level-geometry`                                                                   |
| Draw one place                | [`--rect`](/cli/level/render-map#rect), its corners in metres: `--rect -100,-100,200,200` |
| Look under a roof             | [`--top`](/cli/level/render-map#top), a height in metres above which nothing is drawn     |
| Leave out what lies deeper    | [`--bottom`](/cli/level/render-map#bottom)                                                |

An underground level needs `--top`: drawn whole, it shows only the outside of its walls and ceilings. For `labx8`,
`--top -9` opens the upper rooms. The command prints the lowest and the highest point of the level, so you can choose a
height between them. With `--bottom` as well you get one floor.

## Change what it shows

- `--show` adds things that a map leaves out: `props`, `items`, `weapons`, `lamps` or `grass`. Repeat it for each.
- `--hide` removes `water`, `shadows`, `lights` or `wallmarks`. Without `lights`, no lamp or campfire leaves a bright
  spot on the ground, but an underground level is dark.
- [`--water`](/cli/level/render-map#water) chooses the water. By default it is flat, in the average colour of its
  texture. `sky-reflection` is the water of the engine, which is nearly black from above.
- `--weather` and `--time` choose the light, such as `--weather default_clear --time 15:00`. By default it is the
  weather `map`, which the original games have for this purpose. It has no sun, so it is even and has no long shadows.

## Match the game's own maps

The light and the colours are the engine's defaults, changed by what the game's `configs/default_controls.ltx` sets.
Your own `user.ltx` is not read. Such a map is darker than those the games ship. To come close to them, raise the
exposure:

```powershell
xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./maps --console "r__exposure 1.75"
```

[`--console`](/cli/level/render-map#console) takes the game's own commands for light and colour, one each time. The
maps still differ: those the games ship have land outside the level, sharper detail and greener water.

## Use it in the game

The game reads maps from `textures/map` as `.dds`. [Convert](/cli/guides/convert-textures) the picture there:

```powershell
xrf-cli dds convert ./maps/map_zaton.png --dest ./gamedata/textures/map/map_zaton.dds --format bc3
```
