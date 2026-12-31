# Make a bump map

A bump map gives a flat surface relief. X-Ray needs three things for one: the texture `wall_bump.dds`, a second one
named `wall_bump#.dds`, and an entry in `wall.thm` that names the first.

## 1. Make the two textures

You need a picture of the heights, where bright is high:

```powershell
xrf-cli dds make-bump ./wall_height.png --dest ./gamedata/textures/wall/wall
```

```txt
Generated ./gamedata/textures/wall/wall_bump.dds and ./gamedata/textures/wall/wall_bump#.dds from ./wall_height.png
```

`--dest` is the texture that gets the relief, without `_bump` and without an ending. If it has a bump map already, the
command stops; [`--force`](/cli/dds/make-bump#force) replaces both textures.

| To                                     | Use                                                                                           |
| -------------------------------------- | --------------------------------------------------------------------------------------------- |
| Make the relief deeper or flatter      | [`--virtual-height`](/cli/dds/make-bump#virtual-height), 0.05 by default                      |
| Set how much the whole surface shines  | [`--gloss-constant`](/cli/dds/make-bump#gloss-constant), from 0 to 1, 0.5 by default          |
| Set it for each place, from a picture  | [`--gloss`](/cli/dds/make-bump#gloss), or `--gloss-alpha` for the transparency of the heights |
| Use a normal map that you already have | [`--normal-map`](/cli/dds/make-bump#normal-map), in the size of the heights                   |

With `--format bc7`, the result is more exact but loads only in renderers for DirectX 11.

## 2. Name it in the descriptor

The engine does not look for `_bump` files by itself. It reads the name from the `.thm` beside the texture. If the
texture has one, change it:

```powershell
xrf-cli xray-thm set-field ./gamedata/textures/wall/wall.thm --bump-mode use --bump-name 'wall\wall_bump'
```

If it has none, [create it](/cli/guides/texture-descriptors#create-a-descriptor) with the same options:

```powershell
xrf-cli xray-thm write ./gamedata/textures/wall/wall.dds --bump-mode use --bump-name 'wall\wall_bump'
```

The name is relative to `textures`, with backslashes and without an ending.

## 3. Check it

```powershell
xrf-cli xray-gamedata verify ./gamedata --checks textures --verbose
```

If the named texture does not exist, the engine uses a flat one instead, so the surface has no relief but still costs as
much to draw. This happens when a `.thm` is copied from another project. The check reports it as `textures.bump`.

## Change or remove a bump map

[`xray-thm patch-bump`](/cli/xray-thm/patch-bump) changes only this entry:

```powershell
xrf-cli xray-thm patch-bump ./wpn_pm.thm --to 'wpn\wpn_pm\wpn_pm_bump'
xrf-cli xray-thm patch-bump ./tile_walls_red_01.thm --off
```

`--to` changes the name. It does not turn on a bump map that is turned off; the command in step 2 does. `--off` turns it
off and clears the name.

## Find bump maps that do not fit

A texture pack can replace a texture and forget its bump map. Nothing is missing then, but the relief shows cracks where
the picture has none. [`xray-thm bump-alignment`](/cli/xray-thm/bump-alignment) compares each texture with its bump map:

```powershell
xrf-cli xray-thm bump-alignment ./gamedata --source directory --prefix textures\wall
```

```txt
96 descriptors, 49 declaring a bump; 48 sets compared, 1 missing a diffuse, 0 missing a bump, 0 unread
42 aligned, 4 doubtful, 2 mismatched (2 with their own bump), 0 featureless; 2 borrow another's bump
textures\wall\wall_yellow_gate.thm: its own bump does not follow it, correlation -0.04 against chance 0.14
```

Look at the textures that it names. The result is an estimate from the edges in both pictures, so a named texture can
still be right, and the exit code is 0 in any case. A texture that uses the bump map of another one on purpose often
fits only roughly, and is counted apart.

To check a pack together with the game it is for, name both, the pack first:

```powershell
xrf-cli xray-thm bump-alignment ./texture-pack C:\Games\Anomaly --source auto --report ./bumps.json
```
