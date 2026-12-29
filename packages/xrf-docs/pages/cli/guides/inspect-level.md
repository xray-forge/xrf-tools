# Inspect a level

Four commands read a compiled level, the files the game loads from `levels\<name>`, and report on it. None of them
changes a file.

| Command                                  | Answers                                                |
| ---------------------------------------- | ------------------------------------------------------ |
| [`info`](/cli/xray-level/info)           | What the level holds                                   |
| [`verify`](/cli/xray-level/verify)       | Whether the game can draw it and find paths on it      |
| [`materials`](/cli/xray-level/materials) | Which game material lies beneath each surface          |
| [`albedo`](/cli/xray-level/albedo)       | Which textures are darker or brighter than real matter |

## Choose the level

Name a directory of unpacked level files:

```powershell
xrf-cli xray-level info ./gamedata/levels/zaton
```

Or name a level of an installed game, which may keep it in archives. `--root` is the directory of the game and `--level`
the name of the level:

```powershell
xrf-cli xray-level info --root C:\Games\Anomaly --level zaton
```

```txt
Read compiled level levels\zaton
Built by xrLC version 14, quality 1
97 sectors, 420 portals, 55 static lights, one of them the sun
Shader table entries: 922
Visuals: 25935, drawable: 17854, with fast path: 7257
level.geom: 41 vertex buffers, 16 index buffers, 131 slide windows
level.geomx: 19 vertex buffers, 11 index buffers, 0 slide windows
```

With `--root` alone, the command fails and lists the levels it found.

## Check a level

```powershell
xrf-cli xray-level verify ./gamedata/levels/zaton
```

The check fails, with exit code 3, when:

- the geometry is broken: a visual uses vertices or indices that do not exist, or vertices in a format that level
  compilers do not write;
- a sector or a portal refers to something that does not exist, or a portal is not a polygon;
- a node of the AI map, `level.ai`, is linked to itself.

Some problems are only warnings, because the levels of the original games have them too:

- a link of the AI map leads one way, with no link back;
- a part of the AI map cannot be reached from the rest;
- a space restrictor cuts the AI map into parts.

Add [`--verbose`](/cli/shared-options#verbose) to print each finding with its place in the level. Multiplayer levels may
have no `level.ai`; the checks of the AI map are skipped for them.

## Find the game material of a surface

A game material decides how footsteps on a surface sound, how a bullet passes through it and whether grass grows on it.
A compiled level stores materials only in its collision geometry, `level.cform`. `xray-level materials` finds the
collision beneath each drawn surface and reports the materials there by area:

```powershell
xrf-cli xray-level materials --root C:\Games\Anomaly --level zaton --report zaton-materials.json
```

```txt
Reading the materials beneath compiled level levels\zaton
917 surfaces over 19358587 square metres, 52% of it on collision faces of 24 materials
```

The [report](/cli/guides/reports) has an entry in `surfaces` for each surface:

```json
{
  "shader": "effects\\lightplanes",
  "textures": ["glow\\glow_galogen"],
  "area": 20.24,
  "materials": [
    { "name": "materials\\tin", "share": 0.9 },
    { "name": "materials\\metal", "share": 0.1 }
  ],
  "uncoveredShare": 0.6
}
```

Here 60% of the surface lies on no collision, and nine tenths of the rest lie on tin. Two results are normal:

- part of a surface lies on no collision: foliage, grass and the land beyond the playable area have none;
- the material is `default`: the author of the level did not choose one.

With `--root`, the names come from the game's `gamemtl.xr`. A level named by its directory gets only their numbers.

## Measure how dark the textures are

Albedo is the part of the light that a surface reflects. In reality it lies between about 0.03, charcoal, and 0.9, fresh
snow. `xray-level albedo` compares the textures of the level with that range, which helps to find textures that will
look wrong under physically based lighting:

```powershell
xrf-cli xray-level albedo --root C:\Games\Anomaly --level zaton --report zaton-albedo.json
```

```txt
Measuring the albedo of compiled level levels\zaton
921 surfaces, 42 writing no albedo; 330 base textures, 325 measured
Against linear 0.03 to 0.9: 95 dark, 230 within, 0 bright; median albedo 0.057, median coarse spread 1.20 stops
```

- A texture counts as `dark` or `bright` by its median pixel, so a highlight or a black border does not decide it.
- The coarse spread says how far apart the light and dark parts of a texture are, in stops. Light and shade painted into
  the texture make it wider, and so does a texture that holds several unlike materials.
- The report has an entry in `textures` for each texture. Its `albedo` has the `verdict`, `dark`, `within` or `bright`,
  and the `median`.
- Glass, water, glows and other blended or self-lit surfaces are left out. So are detail textures and the models that
  the spawn places.

The command always needs `--root` and `--level`, because it looks for the textures in the whole game. `--root` can also
be a `gamedata` directory. Dark or bright textures do not make it fail.
