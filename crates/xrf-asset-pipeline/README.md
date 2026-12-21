# xrf-asset-pipeline

Turns a whole gamedata into rawdata, the tree people edit, and compiles it back into the gamedata the game loads. It
owns the rules saying which file becomes which, the records both trees keep, and the comparison of two gamedata trees.
The crates converting one kind of asset, such as `xrf-object-rawdata` and `xrf-level-rawdata`, know nothing of it.

## Operations

- `GamedataDecompiler::decompile_opt` writes rawdata from anything `xrf-vfs` mounts, an installation's archives
  included. Run again into the same tree, it never loses work: a file changed since the last run is left alone where the
  gamedata gives what it gave then, and refused by name where it gives something else, until that one file is forced.
  The files of one directory are written all or none.
- `GamedataCompiler::compile_opt` compiles the tree into gamedata and writes only the files whose bytes changed. Its
  `GamedataProfile` says how much work a level's light is worth: `release` for what ships, `dev` for a draft. One
  directory is never built by both. A unit is up to date while its rule version, every file it read or used, and every
  file it wrote are as the record says. `release` builds every unit; `dev` leaves one up to date as it is.
  `GamedataTargets` build only the units of some rules or levels, with the levels a game spawn among them is built
  from; a unit left out stays, and is named stale where it is not up to date. A compile that only checks builds and
  writes nothing, so it can guard a commit. Orphans are named, and deleted only where `clean` asks. A game spawn
  written over another is named, as games saved with the old one do not load. The result's `timings` say where the
  time went: each rule's units summed with its slowest, and each level part settled, when it started and its steps
  with their phases. A unit left stale is not timed.
- `GamedataCompiler::survey` counts each kind's and level's units as up to date, stale or never built, as a compile that
  only checks would find them, so a tool can offer what to build; it creates nothing. A level counts once, as its least
  current part stands.
- `GamedataComparer::compare_opt` holds one gamedata to another: an unchanged decompile compiles back into the gamedata
  it came from. Files are compared byte for byte, and those two compiles of one source may write otherwise by what the
  engine reads of them (below). Those found alike are counted apart from identical files, and one that differs names
  how.

A file neither tree can account for is a finding, never a guess. It is refused with its reason, or named as an orphan
where a tree holds it and the other side does not give it. A run with findings still writes every other file.

## Rules

A unit is the least that is converted at once: one file of the gamedata, or a level's directory, with the files of
rawdata it is compiled from.

| Rule         | Gamedata                            | Rawdata                                                                     |
| ------------ | ----------------------------------- | --------------------------------------------------------------------------- |
| `game-spawn` | `spawns/*.spawn` of a whole game    | `game_spawn.ltx` in a directory named as the file: the levels it covers     |
| `kept`       | Any other file                      | The same file                                                               |
| `level`      | `levels/<name>/`                    | The Level Editor's scene and the objects it places (below)                  |
| `model`      | `meshes/**/*.ogf`, `meshes/**/*.dm` | `objects/**/*.object`, `objects/**/*.dm.object`, each with its sidecar      |
| `particles`  | `particles.xr`                      | The directory `particles.xr/`: `effects.ltx`, `groups.ltx` and `header.ltx` |
| `spawn`      | `*.spawn`                           | A directory named as the file, as `spawn unpack` writes it                  |

- A directory takes the name of the file it is compiled into, which no gamedata can hold beside that file.
- A model becomes the object the SDK's editors open, where the SDK keeps it, with the `.xrf.json` sidecar a compile back
  follows. An object without a sidecar is an authored one, compiled as the Actor Editor exports it.
- The decompile packs each file's sources back before it writes them. A file that would not come back is kept as it is
  and named with the reason, so a round trip holds whatever the file: a particle library no SDK saved last, a model of a
  kind no object exports to. A model comes back when the engine reads the same of it, any other file byte for byte.
- The detail levels of a progressive model are not kept: a compile builds its own from the whole mesh. Where none is
  worth its faces the model is drawn whole at any distance, which a comparison counts and calls no difference.
- A file its rule does not read is refused, and so is a stray file in a file's directory, or a sidecar without its
  object.
- A decompile can be told to keep a file, or a level by its directory, as it is, even when a rule has sources for it.
  Use this for a kind edited as the game's own file. The record lists what was kept, as it lists what was excluded.
- A game spawn is kept only together with its levels. A level compiled anew cuts its glass into other frames, which the
  kept spawn does not place.
- A tree holding a file in one form refuses the other until the first is deleted: nothing is ever deleted for it.

An SDK source anywhere but where its rule looks, such as a `.level` outside `levels/`, is refused, so that a tree never
carries it as a game file. So are two loose files whose names differ only in case, which the game reads as one.

### Levels

A level is a directory of `levels/` holding a `level` file. Its rawdata is what the Level Editor opens, where the SDK
keeps it: `levels/<name>.level` with its sidecar, the parts in `levels/<name>/`, the objects cut from its geometry in
`objects/levels/<name>/`, and the strips of its tree impostors in `textures/lod/`. Its own textures stand in
`levels/<name>/textures/`: its build and compile find a texture there before `textures/`, as the game finds a level's
own texture before the shared one.

- A decompile reads the gamedata's `gamemtl.xr`, `shaders.xr` and `shaders_xrlc.xr`, and the game spawn, whose entities
  may have been edited since the level was built. It then builds the scene as a compile would: a level that would not
  build, or whose textures lack a `.thm` or an image the compile loads, is kept as its files, each by its own rule.
- An image the compile loads that the gamedata holds only as the level's map of an implicitly lit texture, as a game
  ships its terrain's, becomes one of the level's own textures: the map's colour is the image's, and its alpha the light
  a compile bakes again.
- A file of the level the scene does not give, such as `level.snd_env`, is kept beside the scene. What the scene could
  not hold is listed as incomplete, and is a finding.
- A compile runs the build and `xrf-level-compiler` in memory, then writes what the game loads. Every object, texture
  and library they read is read through the tree and kept on the record. The level keeps the GUID and the box of its
  AI map, so a spawn built against it still stands.
- A level is recorded as four parts, each rebuilt alone where its inputs changed (`LevelPart`): `level-build` makes
  `build.prj`, `build.aimap` and `build.details` from the scene, and writes the files no step writes; `level-geometry`
  compiles the geometry and its light from `build.prj` and makes `build.cform`; `level-details` and `level-ai` read
  those, and `build.lights` from the gamedata. An edit that leaves `build.prj` as it was, such as a moved spawn element,
  bakes no light; one to the details or the AI map rebuilds that part alone.
- The levels compile beside the other units, as none reads what another unit writes, and the game spawns after them.
  Where the CPU traces the rays, two levels compile at once: one level leaves some threads idle, and a second fills
  them. Each holds its scene in memory, so no more than two. Where a GPU traces them, levels compile one at a time,
  because two lights would share that GPU and its memory. A level's parts finish in order, and when one fails no other
  level is started. The AI map compiles alongside the geometry and its light once the geometry has written
  `build.cform`, seconds in, and waits in memory for its turn.
- A level whose scene would lose a shipped breakable part is kept as its files: the parts are numbered in the scene's
  order, and each number after the lost one would name another. A part no breakable places is no loss: its glass is
  held as an object the scene does not place, and the compile writes no file for it.

### The game spawn

A spawn is built from its levels once they are compiled, by `xrf-spawn-builder`. The recipe names the levels, and may
name another for the actor to start on:

```ini
[game_spawn]
levels = zaton, jupiter, pripyat, labx8, jupiter_underground
start = zaton
```

- A decompile writes the recipe only where the levels it read build the shipped spawn again, by `GameSpawnVerifier`. A
  spawn edited since is held as its objects, by the `spawn` rule, and the report names the first difference of each
  kind.
- Both read the levels from `configs/game_levels.ltx` and each section's class from `configs/system.ltx`.
- A compile takes each level as it has just compiled it. A level no unit of the tree gives refuses the spawn.

### What a comparison forgives

| File                      | The same where                                                                               |
| ------------------------- | -------------------------------------------------------------------------------------------- |
| A model, a breakable part | The engine reads the same of it (`xrf-object-rawdata`'s `ObjectVerifier`)                    |
| A game spawn              | A game starts from it alike (`xrf-spawn-builder`'s `GameSpawnVerifier`)                      |
| `level.spawn`             | Its entities are alike, each held as a game spawn's (`GameSpawnVerifier::verify_entities`)   |
| A level's breakables      | Each part's glass stands where the reference's does in the world (see below)                 |
| `level.ai`                | Its nodes stand and link alike, and at most 15% have another cover (`xrf-level`'s comparers) |
| `level.cform`             | At most 3% of its faces are in one alone, whatever their order                               |
| `level.details`           | It plants alike, and at most 1% of the planted slots are lit more than a step otherwise      |
| `level.ltx`               | Its fields hold the same values, whatever the layout                                         |

A build fits each breakable part's box anew and cuts the part into fragments at random, so two builds of one glass
write the part in frames of their own, with other bones, and place its `breakable_object` otherwise. Where a level's
`level.spawn` or a part differs, each part its spawn places is placed in the world as the engine places it, `setXYZ` of
the entity's angles at its position, and held to the reference's part of its path placed by the reference's spawn
(`ObjectVerifier::compare_placed`): each texture and shader's faces, each to one whose corners stand within a
millimetre in winding order, their normals within half a degree and their texture coordinates alike. The normals have
the wider bar as each build smooths them in its own frame, the editor out of corners rounded at the level's scale. A
part whose glass stands alike is equivalent, whatever its bones; so is a spawn, the level's or the game's, that differs
in nothing but where the breakables placing those parts stand and turn. A part whose glass stands otherwise names how.
A part only the reference holds that no breakable of its spawn places is never read by its game: it is `unread`, no
finding.

A level's render geometry and light maps are compared byte for byte, and where they differ the level's light is
measured on its surfaces (`LevelLightComparer`): each lightmapped face sampled at four points through its own lightmap
coordinates, filtered as the game samples them, and each vertex-lit vertex's colour, sun and sky. A bake shrinks a
chart whose light is even enough, so one step of light moves every chart packed after it; the measure finds each
surface wherever its chart lies. The first of the level's differing light files names how many points lie within 2, 8
and 32 steps of 255 and the worst; the others name that file. They stay differences: no bar is set for how far apart
two bakes may lie. Two levels are not measured where their geometry differs, or a surface is lit by its vertices in one
and by lightmaps in the other.

Names starting with `.git`, a readme or licence at the root, `.idea` and `.DS_Store` belong to the repository, the
editor or the host a tree is kept with. They are neither listed nor compared, and neither is a gamedata's store,
`.xrf-build`. New files take the engine's lowercase
names; a file already in a tree keeps the spelling it has.

## Records

| File               | Written by | Holds                                                                                          |
| ------------------ | ---------- | ---------------------------------------------------------------------------------------------- |
| `rawdata.xrf.json` | Decompile  | The tool version, what was excluded and kept, and the digest of each file as it was decompiled |
| `build.xrf.json`   | Compile    | The tool version, the profile, and for each unit its rule's version and files                  |

A unit's files are those of rawdata it read, those other units gave and it used, those it wrote, and those it handed on
to later units: a level's `build.*` files, which the game does not load. A `dev` compile keeps what it hands on in the
gamedata's `.xrf-build` store, so a later compile builds one part of a level from it rather than the parts before. The
store is a cache: a file in it is taken only with the digest the record names, its part built again otherwise.

Both results count the files written and unchanged by rule; a compile also counts the files of units it left up to
date. Each record is written last and marks its tree: both
operations refuse to write into a directory that holds files but no record of theirs. Entries are sorted, one to a line,
so a commit shows which files changed. Both operations refuse a rawdata record of a later version, rather than ignore
what it adds.

## Checks

Run `cargo test -p xrf-asset-pipeline` from the repository root. The tests generate their own trees.
