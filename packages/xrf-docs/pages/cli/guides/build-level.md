# Build and compile a level

Two commands turn a Level Editor scene into a level the game loads. They need no SDK:

1. [`xray-level build`](/cli/xray-level/build) writes what the scene places, such as spawns and sounds, and the input of
   the compilers.
2. [`xray-level compile`](/cli/xray-level/compile) turns that input into geometry, light, grass and the AI map.

You need:

- the scene, a `.level` file with its directory of parts. It can come from the Level Editor or from
  [`xray-level decompile`](/cli/guides/decompile-level);
- the objects the scene places, in `rawdata/objects`;
- the `gamedata` directory of the game, with `gamemtl.xr`, `shaders_xrlc.xr` and the textures with their `.thm` files.

## Build the scene

The examples run in the directory that holds `gamedata` and `rawdata`, and write to a new directory, so the game's own
level stays as it is:

```powershell
xrf-cli xray-level build ./rawdata/levels/zaton.level `
  --dest ./compiled/levels/zaton --game-materials ./gamedata/gamemtl.xr
```

The output names every file it wrote and whether it is new, changed or the same as before.

- Objects are read from `objects` beside the scene's `levels` directory. If they are elsewhere, or in several places,
  give each directory with [`--objects`](/cli/xray-level/build#objects).
- Textures of grass and distant trees are read from `gamedata/textures` beside `rawdata`. Name another directory with
  [`--textures`](/cli/xray-level/build#textures).

## Compile the level

```powershell
xrf-cli xray-level compile ./compiled/levels/zaton --gamedata ./gamedata --quality draft
```

`--quality draft` estimates the light quickly. Leave it out for the final compile, which lights the level as the scene's
build options ask.

`--gamedata` names the materials, shaders and textures. You can leave it out when the level is already in the `gamedata`
that has them.

The command runs four steps, `geometry`, `light`, `details` and `ai`. It checks the input of all of them first, so a
missing file stops it at once and not after minutes of work.

::: tip Levels without grass or an AI map
Underground levels often have no grass, and multiplayer levels no AI map. The compile then stops with "The details step
needs build.details" or "The ai step needs build.aimap". Name the steps the level has:

```powershell
xrf-cli xray-level compile ./compiled/levels/labx8 --gamedata ./gamedata --steps geometry,light,ai
```

:::

### Textures outside `gamedata`

If you decompiled the level with [`--textures`](/cli/xray-level/decompile#textures), give both commands the same directory:

```powershell
xrf-cli xray-level build ./rawdata/levels/zaton.level `
  --dest ./compiled/levels/zaton --game-materials ./gamedata/gamemtl.xr --textures ./level-textures

xrf-cli xray-level compile ./compiled/levels/zaton --gamedata ./gamedata --textures ./level-textures
```

The build reads textures from that directory only, so it must hold every texture of the grass and the distant trees. The
compile looks there first and then in `gamedata`.

The build may say that it did not find `shaders.xr` beside the textures. It then does not check the shaders of breakable
glass and boards. The result is the same.

## Check the result

```powershell
xrf-cli xray-level verify ./compiled/levels/zaton
```

[Inspect a level](/cli/guides/inspect-level#check-a-level) explains the findings. Then keep a copy of the game's level
and copy the new files over it. You can also write there directly: give both commands the game's directory and
`--force`.

## Compile again after a change

Both commands refuse to replace files. Add `--force` when you repeat them. It also removes files of the last run that
the scene no longer gives, such as the sounds of a scene that lost its last sound.

Build again after every change to the scene, then compile only what the change affects:

| Changed                           | Compile                                                       |
| --------------------------------- | ------------------------------------------------------------- |
| Spawn elements, sounds, particles | Nothing, the build wrote them                                 |
| Shapes, to look at them quickly   | `--steps geometry`, which gives the level flat, neutral light |
| Geometry, surfaces or lights      | `--steps geometry,light,details`, and `ai` for its cover      |
| Grass                             | `--steps details`                                             |
| The AI map                        | `--steps ai`                                                  |

`light` runs only together with `geometry`.

To let the CLI find out what needs compiling, keep the level in a
[whole `gamedata` compiled from sources](/cli/guides/gamedata-sources#compile-while-you-work).

## Update the game's spawn

A game does not read the `level.spawn` of a level. It starts from one file built from all of its levels,
`spawns/all.spawn`. Build that file again after a change to the entities or the AI map:

```powershell
xrf-cli xray-spawn build ./gamedata --force
```

This replaces `./gamedata/spawns/all.spawn`. [`xray-spawn build`](/cli/xray-spawn/build) lists the options, such as
another destination.

If you compile a level again without changing its AI map, `level.ai` keeps its identity and the existing spawn still
fits.

## If a command refuses the scene

| Message or cause                                       | What to do                                                                                                                            |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| "name the game materials to build it"                  | Add `--game-materials` with the path of `gamemtl.xr`                                                                                  |
| A step needs `shaders_xrlc.xr` or a `.thm`             | Name the game's `gamedata` with `--gamedata`                                                                                          |
| A terrain texture "has no image"                       | Copy `terrain/terrain_*.dds` of the original level to `textures/terrain`, or [decompile the level](/cli/guides/decompile-level) again |
| "already holds what this run writes"                   | Add `--force`, or write to another directory                                                                                          |
| A part belongs to another scene, or a group is damaged | Open the scene in the Level Editor and save it, then build again                                                                      |
| More than 128 distant tree images                      | Leave out `--sdk-impostor-atlas`, which sets the SDK's limit                                                                          |

[Level compilers](/cli/guides/level-compilers) explains the steps, the quality and the use of the graphics card.
