# Decompile a level

[`xray-level decompile`](/cli/xray-level/decompile) turns a compiled level back into a scene that the SDK's Level Editor opens. Use
it to change a level whose sources you do not have, then [build and compile it](/cli/guides/build-level).

You need the level as files on disk, in the `gamedata` directory it belongs to. A level that is still in an archive has
to be [unpacked](/start/game-files#unpack-a-game) first. To decompile everything in `gamedata` at once, see
[Edit gamedata as sources](/cli/guides/gamedata-sources).

## Run it

From the directory that holds `gamedata`:

```powershell
xrf-cli xray-level decompile ./gamedata/levels/zaton --dest ./rawdata/levels/zaton.level
```

The name of the `.level` file becomes the name of the level. The command writes:

| Path                                          | Contents                                            |
| --------------------------------------------- | --------------------------------------------------- |
| `rawdata/levels/zaton.level`                  | The scene                                           |
| `rawdata/levels/zaton/*.part`                 | Its parts: lights, sounds, spawn elements and so on |
| `rawdata/levels/zaton.level.xrf.json`         | A record of where everything came from              |
| `rawdata/objects/levels/zaton/*.object`       | The geometry, each object with a record of its own  |
| `gamedata/textures/lod/lod_*.dds`, `*_nm.dds` | Images of distant trees, if the level has any       |
| `gamedata/textures/det/det_*.dds`             | Textures of the grass, if the level has any         |
| `gamedata/textures/terrain/terrain_*.dds`     | The terrain image, if only the level has it         |

::: warning Textures go to the `gamedata` beside `rawdata`
In this example that is the `gamedata` you decompile from, which gets new files in `textures`. The build looks for them
there. Textures of the game that are already there stay as they are, also with `--force`. This includes the terrain image of an
earlier run: delete it if the level has a new one. To write somewhere else, name a directory with
[`--textures`](/cli/xray-level/decompile#textures), and give the same one to
[the build and the compile](/cli/guides/build-level#textures-outside-gamedata).
:::

## What comes back

A compiled level no longer holds everything its author made, so parts of the scene differ from the original.

| In the compiled level         | In the scene                                                                              |
| ----------------------------- | ----------------------------------------------------------------------------------------- |
| Static geometry               | One object for each sector, `zaton_sector_<N>`, because the compiler merged the originals |
| Trees                         | One object for each model, `zaton_tree_<N>`, placed as often as the level has it          |
| Collision that is never drawn | `zaton_collision`, with invisible walls and the like                                      |
| Occluders, `level.hom`        | `zaton_hom`                                                                               |
| Sound occluders, `level.som`  | `zaton_som`                                                                               |
| Ladders                       | `zaton_ladder_<N>`                                                                        |
| Breakable glass and boards    | `zaton_breakable_<N>`; one that nothing places is `zaton_unplaced_breakable_<N>`          |
| Everything the spawn places   | Spawn elements, zones with their shapes, patrol paths                                     |
| Lights, glows, sounds, fog    | The same                                                                                  |
| Grass, `level.details`        | One object for each model, `zaton_detail_<N>`, planted as in the level                    |

- A compiled level does not name the textures of its grass. The command cuts them out of `build_details.dds`, the image
  that holds them all, and gives them new names. One new texture can hold several kinds of grass.
- The original games keep the image of the terrain only in the level. The command copies it to `textures`, where the
  compile looks for it.
- Wall marks come back as wall marks. The copies the compiler baked into the geometry are left out, or a new build would
  draw them twice.
- If a sector draws nothing but trees, the scene has no sectors and portals at all. The record names the empty sectors.
- Entities of a kind the command cannot read are left out with a warning, and the record gives the reason for each. This
  concerns some multiplayer items, and entities in the format of Shadow of Chernobyl or Clear Sky.
- Whatever is left out, the last lines of the output count it by the file it came from.
- If `gamemtl.xr` has no material for occluders, as in Clear Sky, the level's `level.hom` stays out of the scene.

### Surface materials

The compiler forgets which game material and compiler shader a surface had. The command works them out from the collision
beneath the surface and from the way it is lit. It reads `gamemtl.xr` and `shaders_xrlc.xr` of the level's `gamedata`
for this.

To give every surface the editor's defaults instead, use [`--surfaces defaults`](/cli/xray-level/decompile#surfaces).

## Reuse the original objects

If you have a library of objects, such as the SDK's `rawdata/objects`, name it:

```powershell
xrf-cli xray-level decompile ./gamedata/levels/zaton --dest ./rawdata/levels/zaton.level `
  --library C:\SDK\rawdata\objects
```

Objects of the library that the command finds in the geometry come back as placed objects, not as part of a sector. They
are copied to `rawdata/objects`, so the scene opens without the library. Geometry that matches no object of the library
stays in the sectors. Grass and trees that the library has get their original names too, instead of new objects.

## Choose the spawn

The game takes the objects of a level from its game spawn, `spawns/all.spawn`, and mods often change that file and not
the level's own `level.spawn`. The command therefore reads the entities from `all.spawn` when it exists.

To read another game spawn, such as `spawns/test.spawn`, add `--spawn test`. The record lists every object that
`level.spawn` and the game spawn disagree on.

## Decompile again

An existing scene is never replaced by accident: the command stops before it writes anything. With
[`--force`](/cli/xray-level/decompile#force) it replaces the scene **and your changes to it**, and removes the parts and
objects of this level that it no longer writes.

The same level always gives the same scene.
