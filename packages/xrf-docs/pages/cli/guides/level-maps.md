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

## Draw many levels

Repeat `--level` for each level, or use `--all-levels`:

```powershell
xrf-cli level render-map ./gamedata --source directory --all-levels --dest ./maps --pixels-per-metre 1.5
```

With [`--pixels-per-metre`](/cli/level/render-map#pixels-per-metre) every map has the same scale, so a small level gets
a small picture. Without it, the longer side of every map is the same.

A wrong name stops the command before it draws anything. If one level cannot be drawn, the command draws the others,
names that level and ends with exit code 1.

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

## Mark objects on the map

[`--annotate`](/cli/level/render-map#annotate) marks a kind of the level's objects. Repeat it for each kind:

```powershell
xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./maps --annotate smart-terrains --annotate level-changers
```

The marks go into an SVG beside the map, `map_zaton.svg`. It has the size of the map and a group for each kind, so you
can lay it over the map and hide a kind in a vector editor. With `--annotations over` they are drawn into the map
instead.

Smart terrains always have their names, level changers the level they lead to, and graph points their vertex. `--label`
names the other objects too.

If a file of the level that holds a kind you ask for cannot be read, the command names the file and draws the rest. A
[report](/cli/guides/reports) lists it under `unreadable`.

With `--annotations over` the names use a font of your system, so they can look different on another computer. They need
Segoe UI, Arial or another common font: without one, the names are missing.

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

The game reads maps from `textures/map` as `.dds`. Draw into that directory with `--format dds`. `--force` replaces the
maps that are there:

```powershell
xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./gamedata/textures/map --format dds --force
```

This is a BC7 texture, which the DirectX 9 renderers of the games cannot read. For them, draw a PNG and
[convert](/cli/guides/convert-textures) it:

```powershell
xrf-cli dds convert ./maps/map_zaton.png --dest ./gamedata/textures/map/map_zaton.dds --format bc3
```

To fill the empty parts of a map with a colour, use [`--backdrop`](/cli/level/render-map#backdrop), such as
`--backdrop 20262b`.
