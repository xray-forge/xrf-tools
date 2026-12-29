# xray-level-rawdata

Converts whole levels between the game's compiled files and the scene of the SDK's Level Editor. The objects of a level,
their OGFs and their sidecars are converted by [xray-object-rawdata](../xray-object-rawdata/README.md).

| Direction                            | Entry point                               |
| ------------------------------------ | ----------------------------------------- |
| Level files ↔ Level Editor parts     | `parts::Level*Conversion` (most)          |
| Level directory → Level Editor scene | `LevelSceneDecompiler::decompile`         |
| … with progress and cancelling       | `LevelSceneDecompiler::decompile_with`    |
| … written to disk, for a front-end   | `LevelSceneDecompiler::decompile_to_path` |
| Level Editor scene → its game files  | `parts::LevelSceneExporter::export`       |
| Level Editor scene → `build.prj`     | `LevelBuildExporter::export`              |
| … the whole Build in memory          | `LevelBuildExporter::build`               |
| … the whole Build into a directory   | `LevelBuildExporter::build_to_directory`  |

The front-end entry points take a `LevelDecompileRequest` or a `LevelBuildRequest`, which fill in the defaults of the
SDK's directory layout. They refuse to overwrite files unless forced, report progress to an `xrf-job` `JobHandle`, stop
between steps once it is cancelled, and return a `LevelDecompileReport` or a `LevelBuildReport`.

The crate root exports the front-ends and their data. `xray_level_rawdata::parts` exports the pieces beneath them, so a
check can run one part against its compiled file; these change with the pipeline.

## A level's parts

The Build writes some level files straight from the scene's parts (`BuilderGame.cpp`). Each decompiles back to its part
and exports again as the editor would. Glows, lights, geometry, details and the AI map pass through a compiler; their
parts are recovered from its output, and exported into the compiler's inputs.

A compiled level keeps no object names, so objects are named `<prefix>_0000` upwards as the editor numbers new ones. The
prefix is the tool's, or the name of the file an object plays or shows.

Part files store floats as `%f` text, so a value that does not fit six decimals is rounded, as the editor's own save
rounds it. The table lists what comes back over vanilla CoP and the other game trees tried, 202 levels in all.

| Conversion                        | Files                                                         | Round trip                                                     |
| --------------------------------- | ------------------------------------------------------------- | -------------------------------------------------------------- |
| `LevelParticleConversion`         | `level.ps_static` ↔ `ps.part`                                 | All 18 of vanilla CoP's files, byte for byte                   |
| `LevelSoundSourceConversion`      | `level.snd_static` ↔ `sound_src.part`                         | 91 files (1,303 sounds) from memory; all but one through text  |
| `LevelSoundEnvironmentConversion` | `level.snd_env` ↔ `sound_env.part`                            | 15 of 20 byte for byte; 5 within 6.1e-5                        |
| `LevelFogVolumeConversion`        | `level.fog_vol` ↔ `fog_volume.part`                           | All 174 files through text                                     |
| `LevelWallmarkConversion`         | `level.wallmarks` ↔ `wallmark.part`                           | All 74 files through the binary part                           |
| `LevelWayConversion`              | `level.game` paths ↔ `way.part`                               | 202 files from memory; all but two through text                |
| `LevelAiMapConversion`            | `level.ai` ↔ `ai_map.part`, `build.aimap`                     | Every plane of vanilla CoP; `labx8`'s cells and links as GSC's |
| `LevelDetailConversion`           | `level.details` ↔ `detail_object.part`, `build.details`       | `mp_darkvalley` built back: objects and slots as shipped       |
| `LevelSpawnPointConversion`       | `level.game` respawn points, `level.env_mod` ↔ `spawn.part`   | 200 of 202 levels through text                                 |
| `LevelEntityConversion`           | `level.spawn`, `level_rs.spawn` ↔ `spawn.part`                | Every packet that reads, but for the rounded floats            |
| `LevelGlowConversion`             | `level`'s glows → `glow.part`                                 | 198 of 202 levels through text; the rest within 7e-7           |
| `LevelLightConversion`            | `build.lights`, `level`'s lights → `light.part`               | Built back exactly over all 186 levels with `build.lights`     |
| `LevelGeometryConversion`         | `level`, `level.geom` → objects, `sector.part`, `portal.part` | Every static triangle of vanilla CoP's 22 levels accounted for |

### Limits of the round trip

- **Particles:** at a pitch of straight up or down the editor's `getHPB` returns no bank, so the matrix comes back a few
  units in the last place off.
- **Static sounds:** the file keeps no distances, so a sound takes a new source's. The export truncates
  `u32(seconds * 1000)`, so a window is saved as seconds that give the same milliseconds (511 ms as `0.511001`).
- **Sound environments:** the CoP SDK writes no `level.snd_env`, since its `MakeEnvGeometry` is commented out; `export`
  ports it. A mesh in another layout is refused.
- **Fog volumes:** a group that is not one emitter and its occlusion volumes is refused, as the Build fails on it.
- **Wall marks:** the file keeps no brush, so the tool takes a new one's. The export drops fans past 512 vertices.
- **Glows:** the fixed-size flag is lost.
- **Lights:** the compiler keeps only the product of brightness and colour, so brightness is the diffuse channel of the
  largest magnitude. A fuzzy light comes back as one light per point, and a light that is only dynamic goes under
  `$static`. The sky and sun of `build.lights` give the light qualities, and the dynamic sun `sun_shadow_dir`, within
  one unit of its sixth decimal. A sun of another sample count, as Clear Sky's can be, keeps a new level's quality.

### Entities

`LevelEntityConversion` converts the server entities between `spawn.part` and the spawn lists: `level.spawn`, and
`level_rs.spawn` for entities marked to respawn in multiplayer (`fl` 1).

- `export` reads each entity's spawn data as its section's class, and takes the name, position and angles from the spawn
  point. A class with a volume, such as a zone or a smart terrain, takes its shapes from the attached shape, and is
  refused without one, as the Build refuses it.
- `decompile` gives each packet a spawn point with its spawn data, and an attached shape for its volume.
- A packet `xray-spawn` cannot read is left out and listed in the scene's sidecar. These have multiplayer sections the
  section table does not map, or come from Clear Sky, Shadow of Chernobyl or a mod with its own classes.
- Ladders and breakables come back as objects instead, where the geometry is decompiled.

`LevelSpawnDataFields` is an entity's `[object_N_spawndata]` section: the fields its packet records, numbered from
`000001` and printed as `CInifile` prints them. A string that holds `"` is refused, since the SDK writes it unescaped.

### Entities from a game spawn

A game starts from its game spawn (`all.spawn`), which mods often edit after it was built. Given one, the decompile
takes its objects on the level instead of the entities of `level.spawn`:

- An object replaces the `level.spawn` packet of the same name, in that file's order. Objects only the game spawn holds
  follow in its own order, and packets it lacks are left out.
- The fields xrAI fills in (`AlifeBuiltFields`: spawn id, game and level vertices, distance, a level changer's
  destination, a zone's artefact spawn offset) come from the `level.spawn` packet, or a fresh entity's without one.
- Graph points come from `level.spawn`, since a game spawn keeps them as graph vertices.

The sidecar's `gameSpawn` records the file, each disagreement between the two, and each update packet the scene cannot
keep. All 6,464 objects of vanilla's `all.spawn` agree with their `level.spawn` packets.

## Decompile a level into a scene

`LevelSceneDecompiler::decompile` takes a level's files in memory (`LevelDecompileSources`), which
`LevelDecompileSources::read_from_directory` reads from a directory. `is_source_file` tells which files it needs. The
steps in [`scene/steps/`](src/scene/steps/) run in this order over one draft, so names come out the same each time:

| Step                 | Gives                                                                                |
| -------------------- | ------------------------------------------------------------------------------------ |
| `LevelMapStep`       | Level options, the map's bound and sector map parts, from `level.ltx`                |
| `LevelGeometryStep`  | Objects, scene objects, sectors and portals                                          |
| `LevelBundleStep`    | Glows, lights and the light qualities, from `level` and `build.lights`               |
| `LevelCompanionStep` | Particles, sounds, sound environments, fog volumes and wall marks                    |
| `LevelDetailStep`    | Detail objects, from `level.details` and `build_details.dds`                         |
| `LevelAiMapStep`     | The AI map, from `level.ai`                                                          |
| `LevelGameStep`      | Ways, spawn points and game modes, from `level.game`, `level.env_mod` and the spawns |

The geometry step reads `level`, `level.geom`, `level.cform`, `level.hom`, `level.som`, `level.wallmarks`,
`level.spawn`, the impostor atlas `level_lods.dds` and `level_lods_nm.dds`, and the breakable parts
`meshes/brkbl#*.ogf`.

The scene's GUID is a content key over every source's name, length and bytes, and over the game spawn where entities
came from it, so the same level always gives the same scene. `LevelSceneInference` lists every choice made where the
files do not say, and `LevelSceneFinding` everything left out.

To add a source, name a file in a step's `FILES`, or a pattern in its `LISTINGS`, and read it in the step's `decompile`.
A new kind of part gets its own step. Use `LevelSceneSources::peek_read` for a file another step decompiles.

### Sectors and static geometry

- Each compiled sector's static visuals come back as one object, `levels\<name>\<name>_sector_<N>`. It keeps the level's
  coordinates and stands at the origin, since a pivot of its own would round points and open seams between sectors.
- Sectors and portals keep their compiled indices, since the Build numbers sectors in the scene's order.
- The editor drops a sector without items and renumbers the rest. So a level with a sector that draws nothing keeps its
  objects but gets no sectors or portals, and each empty sector is a finding.

### Trees

xrLC draws a placement as one tree visual per subdivision of its model, under one `MT_LOD` where the model has an
impostor. `LevelTreeConversion` writes each model once, as the multi-use object `levels\<name>\<name>_tree_<N>`, and a
scene object per placement. `mp_darkvalley`'s 162 tree visuals come back as 19 models and 73 placements.

An impostor's strips are cut out of the level's atlas into `lod\lod_<model>` and its `_nm`. The model's stored box is
widened to the one its impostor was built around, which could hold geometry the level does not draw. A model whose
impostor does not cut comes back without one. Rebuilt, `mp_darkvalley`'s impostors are within 0.05 mm of the shipped
ones.

### Object libraries

Library roots (`LevelDecompileOptions::libraries`), such as an SDK's `rawdata/objects`, are listed once and in name
order, through links and junctions. A link to a directory above it or to nothing, and a file that does not read, become
findings; a directory that cannot be listed is an error. The objects serve three purposes:

- **Placements:** objects the Build merged into the static geometry come back as scene objects that reference them
  (`LevelInstanceMatcher`), and are copied beside the scene's objects with their thumbnails. A placement needs 80% of
  the object's rendered area in the level. With SDK 0.7's objects, 236 of the 237 library placements of `labx8` come
  back, within 0.34 mm; 5 take the name of an object with the same geometry.
- **Detail models:** see [Detail objects](#detail-objects).
- **Shader pairings:** they break ties between compiler shaders that fit a surface.

### Surface materials

With `LevelSurfaces::Infer`, surfaces are split by the game material under their triangles:

- **Game material:** the one of the collision face with the same three points, else of the nearest face within 5 cm
  along the triangle's normal through its centre, else `default`. `level.cform` stores the material's `gamemtl.xr` ID.
- **Compiler shader:** one of `shaders_xrlc.xr` that renders and fits the collision and vertex lighting found. The one
  the libraries pair with the engine shader most is preferred, then the one GSC's objects use most, then the first.

Where the SDK's objects have the same texture and engine shader, the compiler shader is one GSC used for 95.2% of faces,
and the game material for 86.8%.

### Collision-only faces

Collision faces that no render triangle lies on come back as `levels\<name>\<name>_collision`, with a mesh per sector.
xrLC keeps a collision face whole where it splits the render faces over it, so a face under a render triangle of its own
game material counts as covered. Of vanilla's 10,830,486 collision faces, 288,343 are collision-only and 2,646,858 lie
under trees alone.

### Faces the editor or xrLC would refuse

- The Level Editor refuses a mesh of fewer than 4 points and 2 faces (`CDB::MODEL::build`), so a one-face mesh comes
  back halved through its longest edge (`ObjectInference::HalvedFace`).
- The Build adds every wall mark to the static faces as well as to `level.wallmarks`, so the compiled geometry holds
  each decal twice. Static triangles within 1 cm of a wall mark of the same texture are dropped (`decal_triangles`).
- xrLC leaves needles along T-junctions, a millimetre or two across, whose area rounds to zero in single precision, and
  stops on one it is given (`Face::Verify`). They are left out (`needle_triangles`, 54 on `labx8`).

`LevelGeometryStats` counts these, and every triangle read as a face, a two-sided fold or a repeat. Points keep the bits
of the level's vertices.

### Occluders

`LevelOccluderConversion` gives `level.hom` back as `<name>_hom`, with the game material `materials\occ`, and
`level.som` as `<name>_som`, flagged `eoSoundOccluder`, with the lowest numbered game material of each polygon's sound
occlusion factor. A `level.hom` is refused where the game material library has no `materials\occ`, as Clear Sky's.

### Ladders and breakables

The Build cuts faces of a climbable or breakable game material out of the geometry and exports each connected part as an
entity. The decompile puts them back as objects where their packets were, and leaves the packets out of the spawn part:

- A `climable_object` becomes `<name>_ladder_<N>`: its box without the back face, or only the front of a flat one.
- A `breakable_object` becomes `<name>_breakable_<N>`, from `meshes/brkbl#<n>.ogf` without its random fragments. One
  whose part is missing stays an entity. A part no breakable names becomes `<name>_unplaced_breakable_<n>`, which the
  scene does not place.

A placed library object already holds the faces of its ladders and breakables, so a packet that one of them makes, its
box within 5 cm, gives no object of its own (`LevelInstanceCutouts`). This needs the game material library. The SDK's
objects differ from GSC's, so 14 of the 135 ladders of `zaton`, `jupiter` and `jupiter_underground` come back thinner.

### Level map

`LevelMapConversion` reads the map version, the game types, each sector's part of the map and the map's rectangle, which
becomes the level-bound shape `level_bound_NNNN`. The shipped files were saved again after the Build with decimals no
float prints (`126.614072`), so a rectangle comes back as the floats they read as.

Sections the Build does not write itself, such as a multiplayer level's `[*_anomaly_sets]`, come back as the build
options' text. Unknown game types, and a map texture not named after the level, are findings.

### Detail objects

`level.details` keeps each detail model's geometry but neither its object nor its texture's name. A model is matched
against the library objects under `detail\`, by positions, indices and remapped texture coordinates, and the object is
copied beside the scene's. The texture of a match is cut from the atlas.

A model without a match comes back as the level's own object `levels\<name>\<name>_detail_<N>`
(`LevelDetailRestoration`). Its texture is the smallest power-of-two cell of the atlas around the model's coordinates. It
takes in neighbours where a model reaches outside its texture, and models that draw from overlapping cells share one, so
one texture can hold several kinds of grass. With `is_restoring_details` off, as for
the asset pipeline, which keeps the level's own files, or without an atlas that reads, the model is a finding and its
corners plant nothing.

The slots' light is zeroed, as the Build zeroes it before lighting. Decompiled without a library and built again,
`jupiter`, `pripyat`, `zaton` and `mp_darkvalley` give every shipped model and slot, with the same picture on each model.

### AI map

xrAI repacks a node's height and plane when it compiles, so the level's own values would move again. The heights and
planes of `ai_map.part` are therefore the inputs xrAI saves as the level's. Covers are left for xrAI to compute, and the
generator's settings, except the patch size, are the editor's defaults. Against GSC's own part, `labx8`'s 6,781 nodes
have the same cells and links, and heights within a millimetre.

### Write the decompile

`LevelSceneDecompile::write_to_path` stages every file, then puts them in place in this order, so a failed write never
leaves a decompile that looks authored:

1. the sidecars: the scene's `<name>.level.xrf.json` (`LevelSceneProvenance`) and each object's;
2. the objects;
3. the library copies, skipping files that already hold them;
4. the textures, except an original of the game or the library that the textures root holds;
5. the scene.

It follows links below the roots; `write_to_path_with` takes a link policy instead (the CLI's `--refuse-links`).
`into_rawdata_files` returns the same files in memory.

`LevelSceneDecompiler::decompile_to_path` works on the same files, and on the level's terrain images
(`terrain/*.dds`), which a compile needs among the textures (`LevelTerrainImages`):

- Unforced, it refuses an existing scene or level object before it reads the level, and an existing library copy or
  texture before it writes. Names are compared without case.
- Forced, it stages everything before it removes the earlier scene's stale parts and the level's stale objects. Only
  files the editor reads as parts, and objects marked by a decompile's sidecar, are removed.

The sidecar holds each source's digest, each written file with its sources, the inferences and the findings. It holds no
host path, time or tool version, so decompiling the same level again writes the same sidecar.

## Export a scene's game files

`LevelSceneExporter::export` gives the files the Build writes from a scene's parts (`BuildGame`, `BuildWallmarks`), by
name. `level.game`, `level.env_mod` and `level.fog_vol` are always written; the rest only where their tool exports
something. `write_to_directory` stages and writes them, and returns whether each is new, the same or changed.

Every export reads a tool's objects as the editor holds them once loaded, with the members of the scene's groups first.

All 22 vanilla CoP levels decompile and export every such file byte for byte. GSC's own `labx8` scene exports 361 of the
379 packets of the shipped `level.spawn` byte for byte; the other 18 are ladders the Build cuts out of the geometry.

## Build a scene for the level compiler

`LevelBuildExporter::export` writes the `build.prj` the Build hands xrLC (`CompileStatic`, `SaveBuild`) from
`LevelBuildSources`. It refuses a scene of draft quality, whose shaders the Build would swap.

A level decompiled and built again needs no files in between: the build can take the decompile's objects and textures
from memory (`held`).

### build.prj

In order:

1. the sky and the sun generated from the level options;
2. glows;
3. static objects in world space (`BuildMesh`), without occluder, breakable and climbable surfaces and faces of no area,
   and with the backs of two-sided faces;
4. the scene's lights under their controls, portals and wall marks;
5. each material once per texture, the shaders and the sectors.

It differs from the editor in two ways:

- A wall mark's triangle of no area is left out, since xrLC would stop on it. Vanilla `jupiter` has seven.
- Portals are simplified as `CPortal` does (`LevelBuildPortal`: a fitted plane, the convex hull, at most six corners),
  but in double precision. Where that gives the same corners within `EPS_L`, the scene's own are written. A portal of
  fewer than three corners is refused.

### Files beside it

`LevelBuildExport::into_files` gives the files by name:

- `level.hom` (`BuildHOMModel`: an `eoHOM` object's faces and any `materials\occ` surface's);
- `level.som` (`BuildSOMModel`: an `eoSoundOccluder` object's, with its game materials' factors);
- `level.ltx`;
- `build.details` and its atlas, `build.aimap`, the impostor atlas and the breakable parts.

### Entities cut from the geometry

`LevelBuildExport::entities` are the breakables, then the ladders, which `LevelSceneExporter::export` writes first in
`level.spawn`. Both are cut from connected faces of a breakable or climbable game material (`CGeomPartExtractor`).

- A ladder is a `climable_object` at its part's box (`ExportClimableObjects`).
- A breakable is a rigid skeleton `meshes/brkbl#<n>.ogf` with a bone per fragment, and a `breakable_object` at its box
  (`ExportBreakableObjects`). Fragments are drawn from the editor's `CRandom` and differ from the shipped ones. The
  points of vanilla `jupiter`'s 65 breakables come back within a millimetre.

### Multi-use objects and impostors

A multi-use object is written once in its own space, with a reference per placement (`BuildMUObject`). A model flagged
`eoUsingLOD` first gets an impostor (`BuildObjectLOD`): a material of `level_lods` and eight quads through its box. The
512 by 64 strips are merged into `level_lods.dds` and `level_lods_nm.dds`, DXT5 with mips, up to 4096 a side.
`LevelBuildImpostorLimit::Sdk` keeps SDK 0.7's 2048, which holds 128 strips, and refuses more
(`xray-level build --sdk-impostor-atlas`).

### Details and the AI map

- `build.details` holds only the planted objects, with their coordinates moved into the atlas and the slots' light
  zeroed (`EDetailManager::Export`).
- `build_details.dds` is their textures merged by the editor's packer, 256 a side and up, past its 1024 to 4096, DXT1 with mips and
  transparent cut-out pixels.
- `build.aimap` is each node packed again over the box around every node (`ESceneAIMapTool::Export`).

### In memory or into a directory

`LevelBuildExporter::build` returns a `LevelBuild` with every file of the level's directory, and reads only through its
sources, so the caller knows every file it read.

`LevelBuildExporter::build_to_directory` builds a `LevelBuildRequest` into a level directory: the compiler's files where
the request names game materials, then the game files. Unforced, it refuses a directory that holds any file it owns
(`LevelBuildRequest::get_outputs`) before it reads the scene. Forced, it replaces them and removes those it no longer
writes. `build_request` and `write` are its two halves, for a job that compiles the level between them.

### Checked results

- Over vanilla CoP, all 380 ladders and 173 breakables come back as objects, and every `level.hom` polygon and AI map
  plane survives a decompile and an export.
- Over 202 levels of every tree checked, each static triangle is read as a face, a two-sided fold or a repeat. In other
  trees, nine underground levels ship no `level.env_mod` or `level.fog_vol`, which an export always writes.
- The decompiled `labx8` compiles in GSC's xrLC and plays. GSC's own `labx8` scene builds the shipped `level.hom` byte
  for byte.
- `mp_darkvalley`, decompiled and built, gives the shipped `level.details`' 14 objects and 39,601 slots, except their
  light.
- Another tree's `l01_test`, decompiled and exported, gives its shipped `build.prj` on all its area, with exact sky, sun
  and dynamic lights.

## Checks

Run `cargo test --locked -p xray-level-rawdata` from the repository root.
