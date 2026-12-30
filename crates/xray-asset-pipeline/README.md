# xray-asset-pipeline

Turns a whole gamedata into rawdata, the tree people edit, and compiles it back into the gamedata the game loads. It
owns the rules that map files between the two trees, the records both trees keep, and the comparison of two gamedata
trees. The conversion of each kind of asset is in its own crate, such as `xray-object-rawdata` or `xray-level-rawdata`.

## Operations

- `GamedataDecompiler::decompile_opt` writes rawdata from anything `xrf-vfs` mounts, including an installation's
  archives. A repeated run never loses work: an edited file is left alone while the gamedata gives the same as before,
  and refused by name once it gives something else, unless that file is forced. The files of one directory are written
  all or none.
- `GamedataCompiler::compile_opt` compiles the tree into gamedata and writes only the files whose bytes changed.
- `GamedataCompiler::survey` counts the units of each kind and level that are up to date, stale or never built, and
  creates nothing. A level counts once, as its least current part.
- `GamedataComparer::compare_opt` compares two gamedata trees. An unchanged decompile compiles back into the gamedata it
  came from.

A file that neither tree explains is a finding: it is refused with a reason, or reported as an orphan when a tree has
it and the other side does not give it. A run with findings still writes every other file.

### Compile options

- `GamedataProfile` sets the quality of level light: `release` for what ships, `dev` for a draft. One directory is never
  built by both. `release` builds every unit, and `dev` leaves one that is up to date.
- A unit is up to date while its rule version, every file it read or used, and every file it wrote match the record.
- `GamedataTargets` build only the units of some rules or levels. A game spawn also builds its levels. A unit left out
  stays as it is, and is reported when stale.
- `check` builds and writes nothing, so it can guard a commit. Orphans are deleted only with `clean`.
- A game spawn that replaces another is reported, since games saved with the old one do not load.
- The result's `timings` cover each rule and each level part. A stale unit is not timed.

## Rules

A unit is the smallest thing converted at once: one gamedata file or a level's directory, with its rawdata files.

| Rule         | Gamedata                            | Rawdata                                                                     |
| ------------ | ----------------------------------- | --------------------------------------------------------------------------- |
| `game-spawn` | `spawns/*.spawn` of a whole game    | `game_spawn.ltx` in a directory named as the file: the levels it covers     |
| `kept`       | Any other file                      | The same file                                                               |
| `level`      | `levels/<name>/`                    | The Level Editor's scene and the objects it places (below)                  |
| `model`      | `meshes/**/*.ogf`, `meshes/**/*.dm` | `objects/**/*.object`, `objects/**/*.dm.object`, each with its sidecar      |
| `particles`  | `particles.xr`                      | The directory `particles.xr/`: `effects.ltx`, `groups.ltx` and `header.ltx` |
| `spawn`      | `*.spawn`                           | A directory named as the file, as `xray-spawn unpack` writes it             |

- A model becomes the object that the SDK's editors open, where the SDK keeps it, with the `.xrf.json` sidecar that a
  compile back needs. An object without a sidecar is authored, and compiles as the Actor Editor exports it.
- The decompile packs each file's sources back before it writes them. A file that would not come back is kept as it is,
  with the reason, such as a particle library no SDK saved last or a model of a kind no object exports to. A model comes
  back when the engine reads the same of it, any other file byte for byte.
- The detail levels of a progressive model are not kept: a compile builds its own from the whole mesh. When none saves
  enough faces, the model is drawn whole at any distance, which a comparison counts but does not call a difference.
- A file or level can be kept as it is even when a rule has sources for it, for a kind edited as the game's own file. A
  level is named by its directory. The record lists what was kept and what was excluded.
- Keep a game spawn only together with its levels. A recompiled level cuts its glass into other frames, which the kept
  spawn does not place.

These are refused:

- a file its rule does not read, a stray file in a source directory, or a sidecar without its object;
- a file in one form while the tree has it in the other, until the first is deleted, since nothing is deleted for it;
- an SDK source outside the place its rule reads, such as a `.level` outside `levels/`;
- two loose files whose names differ only in case, which the game reads as one.

### Levels

A level is a directory of `levels/` with a `level` file. Its rawdata is where the SDK keeps it: `levels/<name>.level`
with its sidecar, the parts in `levels/<name>/`, the objects cut from its geometry in `objects/levels/<name>/`, and the
strips of its tree impostors in `textures/lod/`. The level's own textures are in `levels/<name>/textures/`, searched
before `textures/`.

- A decompile reads the gamedata's `gamemtl.xr`, `shaders.xr` and `shaders_xrlc.xr`, and the game spawn, whose entities
  may have been edited since the level was built. It builds the scene to check it. A level that does not build, or whose
  textures lack a `.thm` or an image the compile loads, is kept as its files, each by its own rule.
- An image that the gamedata has only as the level's map of an implicitly lit texture, such as a shipped terrain,
  becomes one of the level's own textures. The map's colour is the image's, and its alpha is light that a compile bakes
  again.
- A file the scene does not give, such as `level.snd_env`, is kept beside it. What the scene cannot store is listed as
  incomplete, and is a finding.
- A level whose scene would lose a shipped breakable part is kept as its files, since parts are numbered in scene order.
  A part that no breakable places is not a loss: its glass is saved as an object, and the compile writes no file for it.
- A compile builds and runs `xray-level-compiler` in memory, recording every object, texture and library it reads. The
  level keeps the GUID and the box of its AI map, so a spawn built against it stays valid.

A compile rebuilds each of a level's four parts (`LevelPart`) only when its inputs changed:

| Part             | Reads                                                       | Makes                                                                           |
| ---------------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `level-build`    | The scene                                                   | `build.prj`, `build.aimap`, `build.details`, and the level files no step writes |
| `level-geometry` | `build.prj`                                                 | The geometry and its light, `build.cform` and `build.lights`                    |
| `level-details`  | `build.prj`, `build.details`, `build.cform`, `build.lights` | The light of the details                                                        |
| `level-ai`       | `build.prj`, `build.aimap`, `build.cform`                   | The AI map                                                                      |

An edit that leaves `build.prj` as it was, such as a moved spawn element, bakes no light. Levels compile beside the
other units and before the game spawns: two at once when the CPU traces the rays, one when a GPU does. The AI map
compiles beside the light as soon as `build.cform` is made. When a part fails, no other level is started.

### The game spawn

`xray-spawn-builder` builds a game spawn from its compiled levels. The recipe names the levels, and may name another one
for the actor to start on:

```ini
[game_spawn]
levels = zaton, jupiter, pripyat, labx8, jupiter_underground
start = zaton
```

- A decompile writes the recipe only when the levels build the shipped spawn again, by `GameSpawnVerifier`. A spawn
  edited since is unpacked into its objects by the `spawn` rule, and the report names the first difference of each kind.
- Levels are read from `configs/game_levels.ltx`, and the class of each section from `configs/system.ltx`.
- A compile uses each level as it has just compiled it. A level that no unit of the tree gives refuses the spawn.

### Comparison

Files are compared byte for byte, except these. A file found equivalent is counted apart from identical ones, and one
that differs has a reason.

| File                      | Equivalent when                                                                               |
| ------------------------- | --------------------------------------------------------------------------------------------- |
| A model, a breakable part | The engine reads the same of it (`xray-object-rawdata`'s `ObjectVerifier`)                    |
| A game spawn              | A game starts from it alike (`xray-spawn-builder`'s `GameSpawnVerifier`)                      |
| `level.spawn`             | Its entities are alike (`GameSpawnVerifier::verify_entities`)                                 |
| A level's breakables      | Each part's glass stands in the same place in the world                                       |
| `level.ai`                | Its nodes stand and link alike, and at most 15% have another cover (`xray-level`'s comparers) |
| `level.cform`             | At most 3% of its faces are in one alone, in any order                                        |
| `level.details`           | It plants alike, and at most 1% of the planted slots are lit more than a step differently     |
| `level.ltx`               | Its fields have the same values, in any layout                                                |

- Two builds of one breakable have other frames, bones and placements, so parts are compared where the spawn places them
  (`ObjectVerifier::compare_placed`). The faces of each texture and shader must match in winding order, with corners
  within a millimetre, normals within half a degree, and equal texture coordinates. A spawn that differs only in the
  placement of such parts is equivalent. A part that only the reference has and no breakable places is `unread`, not a
  finding.
- Render geometry and lightmaps are compared by bytes. When they differ, `LevelLightComparer` measures the light on the
  surfaces, and the first differing file reports how many points lie within 2, 8 and 32 steps of 255, and the worst.
  They stay differences, since no limit is set. Levels with different geometry, or with a surface lit by vertices in one
  and lightmaps in the other, are not measured.

Names starting with `.git`, a readme or licence at the root, `.idea`, `.DS_Store` and a gamedata's `.xrf-build` store
are neither listed nor compared. New files get the engine's lowercase names, and an existing file keeps its spelling.

## Records

| File               | Written by | Holds                                                                                   |
| ------------------ | ---------- | --------------------------------------------------------------------------------------- |
| `rawdata.xrf.json` | Decompile  | The tool version, what was excluded and kept, and the digest of each file as decompiled |
| `build.xrf.json`   | Compile    | The tool version, the profile, and for each unit its rule's version and files           |

- A unit's files are the rawdata it read, the files of other units it used, those it wrote, and those it handed on to
  later units, such as a level's `build.*` files, which the game does not load.
- A `dev` compile keeps handed-on files in the gamedata's `.xrf-build` store, so a later compile can build one part of a
  level alone. A file whose digest does not match the record is built again.
- Each record is written last and marks its tree. Both operations refuse a directory that has files but no record of
  theirs, and a rawdata record of a later version.
- Entries are sorted, one to a line, so a commit shows which files changed.

## Checks

Run `cargo test -p xray-asset-pipeline` from the repository root. The tests generate their own trees.
