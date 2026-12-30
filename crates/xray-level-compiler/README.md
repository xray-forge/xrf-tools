# xray-level-compiler

Compiles a level from the files `xray-level build` writes (`xray-level-rawdata`'s `LevelBuildExporter`) into the files
the game loads: geometry with lightmaps and collision, lit details and the AI map. Each step ports an SDK compiler and
runs in process. `xrf-cli xray-level compile` and the editor's level compiler use it.

| Step       | Ports           | Reads from the level's directory                                   | Writes                                                                                                                 |
| ---------- | --------------- | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| `geometry` | xrLC's geometry | `build.prj`                                                        | `level`, `level.geom`, `level.geomx`, `level.cform`, `build.cform`, `build.lights`, neutral lightmap and implicit maps |
| `light`    | xrLC's light    | as the geometry, in its pass                                       | the lit lightmap pages and implicit maps, in place of the neutral ones                                                 |
| `details`  | xrDO_Light      | `build.prj`, `build.details`, `build.cform`, `build.lights`        | `level.details`                                                                                                        |
| `ai`       | xrAI `-f`       | `build.aimap`; with full covers also `build.prj` and `build.cform` | `level.ai`                                                                                                             |

Every step except an AI map without covers also reads the game data's `shaders_xrlc.xr` and the textures `build.prj`
names. The game spawn (xrAI `-s`) covers every level of a game at once, so `xray-spawn-builder` builds it.

## Compile a level

- `LevelCompiler::compile` takes a `LevelCompileRequest` and an `xrf-job` `JobHandle`. It reads a level's directory and
  writes each step's files there as the step ends, so a later failure keeps them. Writes are staged, so a failed one
  leaves the old file.
- `LevelCompiler::compile_sources` takes `LevelCompileSources` (the level's files by name, `shaders_xrlc.xr`'s bytes and
  the textures as an `xrf-fs` `FileSource`) and `LevelCompileSettings`, and returns the files as a `LevelCompilation`.
  Every texture is read through the source, so a caller can record what the level was compiled from. `build.cform` is
  handed over as soon as it is made, so an AI map can compile beside the rest.

The request holds:

- `level`: the level's directory;
- `steps`: the steps to run, always in the table's order; every step when empty;
- `gamedata` and `textures`: the game data with `shaders_xrlc.xr`, and the textures roots searched before the game
  data's own `textures`;
- `is_forced`: whether existing outputs may be replaced;
- `backend`, `dxc` and `gpu`: the ray backend (`RayBackend`), DXC's library and `xrf-renderer-core`'s `RenderGpu`;
- `ai_covers` (`AiMapCovers`) and `light_quality` (`LightQuality`).

Before any step runs, a compile refuses:

- the light step without the geometry step;
- a missing input, except one the geometry step writes in the same compile;
- a missing `shaders_xrlc.xr` when a step reads it;
- a texture `build.prj` names with no `.thm` in the textures, when a step reads textures;
- for a directory, an existing output, unless forced.

A job that builds the level first keeps the build's files in memory. `LevelCompiler::check_before_building` runs the
quick checks (steps, `shaders_xrlc.xr`, existing outputs) before the scene is read. `LevelCompiler::prepare` then checks
the directory as if the built files were written, `PreparedLevelCompile::run` compiles, and `LevelCompiler::write`
writes the result, so a refusal writes nothing.

A cancelled job stops the compile with `XrfError::Cancelled`. The `LevelCompileReport` has a `LevelCompileStepReport`
for each step: its time, its statistics, the device that traced its rays, and spans of its work. Spans may run in
parallel, so together they can exceed the step's time.

## Geometry

The geometry step runs xrLC's geometry phases: it welds the mesh and cuts long edges, computes normals and tangents,
builds the collision form and the ray model, splits the mesh into static visuals (progressive above draft quality),
places the multi-use models' trees and LODs, and builds the visual tree and sectors. It also writes `build.lights` from
`build.prj`'s light layers.

Against the SDK's output:

- on `jupiter` the ray models differ in 115 and 83 of 3.09 million faces, and `level.cform` in 1,693 and 1,771 of 2.1
  million;
- on `mp_darkvalley` the ray model is the same.

## Light

The lightmap pages decide which splits join into a visual, so the geometry step bakes the light in its own pass and the
light step only reports it. Without the light step, every lightmapped visual gets neutral light: no static light, a
middle hemisphere and full sun.

- **Vertices** get a sky term smoothed over their neighbours, and vertex-lit ones also static light and sun.
- **Multi-use models** are lit by the sky in their own space. Each placement gets a tree scale and bias by a
  least-squares fit.
- **Lightmaps** are charts of 1 to 510 texels a side on pages of 1024, written as BC3. `lmap#N_1` holds the static light
  with the sun in alpha, `lmap#N_2` the sun with the hemisphere in alpha.
- **Implicit maps** are for textures whose `.thm` marks them implicitly lit, such as terrain's. `<texture>.dds` holds
  the hemisphere in alpha, `<texture>_lm.dds` the static light and sun. As in xrLC, none are lit at draft build quality.
  An unlit one gets neutral maps, so a new level's terrain is lit by the renderer alone. Both need the texture's `.dds`.

`LightQuality::Scene` keeps `build.prj`'s lights and sample counts. `LightQuality::Draft` keeps the sky and the lamps,
regenerates the sun at the Level Editor's quality 1, and lights lightmaps at 3 texels a metre with one sample, and
multi-use models with one sample. The sky stays at the scene's quality because it costs little beside the lightmaps, and
quality 1's 26 directions darken the grass and low bushes.

The light matches xrLC's in distribution, not byte for byte:

- xrLC's tree loses rays that graze a face edge and leaks light there; `xrf-geometry`'s `BvhTracer` stops them;
- charts are packed onto pages in xrLC's order but with different placement;
- multi-use samples are jittered from a fixed seed, where xrLC uses its random source.

On the SDK's runs, 99.56 to 100% of the triangles are in the same charts and the page count is the same. The light is
within the difference between two SDK bakes of a level, and `jupiter`'s terrain map is within p99 6 steps of xrLC's.

## Details

`DetailLighter::light` lights `build.details` as xrDO_Light does and returns the `level.details` to write, with counts
of the slots (`DetailSlotCounts`).

- A slot's corners whose densities are all zero are cleared. A slot that plants nothing, or touches no face of the ray
  model, stays unlit.
- Any other slot is lit at 15 by 15 points, each dropped onto the highest face under it, by every light that reaches the
  slot. The mean is halved and stored as four bits a term.

xrDO_Light first retests the face that last blocked each light, so its result depends on slot order and can be darker.
This one queries every ray in full and gives the same result on any thread count.

On `mp_darkvalley` and `jupiter` the CPU differs from the SDK in one slot of 20,000 to 90,000, by one step. The GPU
matches the CPU on every `mp_darkvalley` slot and on all but 9 of `jupiter`'s 345,801, each one step off. It takes about
20 KB a slot.

## AI map

`AiMapCompiler::compile` turns `build.aimap` into `level.ai` as SDK 0.7's `xrAI -f` does. A node linked to itself is
refused before writing.

- **Covers.** `AiMapCovers::None` stores 0, as xrAI's `-draft` does. `AiMapCovers::Full` computes them as `xrCover`
  does. Corner nodes trace rays toward linked nodes within 30 m, from 1.5 and 0.6 m up, into eight sectors and four
  covers. Every other node mixes the corner nodes within 30 m that a straight walk reaches, weighted by one over
  distance.
- **Identity.** The replaced map's identity is kept while the graph is the same (node count, cell size, cells and
  links), so the existing game spawn still loads the level. Otherwise it is a `ContentGuid` of the graph alone, where
  xrAI draws a random one. `AiMapGuid` says which was used.

Apart from the identity and each node's unused light, a compile without covers equals the SDK's `-draft` file byte for
byte on `labx8` and `jupiter`. With full covers `labx8` is equal too; on `jupiter` every cover is within one step and
99.97% are exact, on either backend.

## Ray tracing

The light, detail and AI steps trace through one ray layer.

| `RayBackend`        | Traces                                                                    |
| ------------------- | ------------------------------------------------------------------------- |
| `Auto`, the default | on the GPU, or on the CPU when no GPU starts or the GPU refuses the scene |
| `Gpu`               | with hardware ray queries; an error when the machine has none             |
| `Cpu`               | on the installed rayon pool; the reference for comparisons with the SDK   |

The GPU backend uses D3D12 when given DXC's library, otherwise Vulkan, on the requested GPU or the high-performance one.
`RayTracing` starts it at the first traced ray and shares it between steps and levels. Each step's report names its
device and, after a fallback, the reason; the log reports the fallback as a warning.

GPU arithmetic can differ from the CPU's in the last bit, and settling a chart can carry that further. On the test
levels lightmap pages are within p90 3 and p99 12 steps of the CPU's, and as close to xrLC's as the CPU's are. Static
vertices and the models' own light are always traced on the CPU.

### Shadow materials

`ShadowMaterials::load` classes each face of the ray model as the SDK's light compilers do:

| Class    | When                                                                                             |
| -------- | ------------------------------------------------------------------------------------------------ |
| `Passes` | the material's compiler shader casts no shadow                                                   |
| `Alpha`  | the texture's `.thm` gives an alpha channel, and it is neither a `lod\` texture nor `level_lods` |
| `Opaque` | anything else                                                                                    |

It fails where the SDK's compilers stop: a texture with no `.thm`, a compiler shader the library lacks, a face whose
material has no compiler shader, or a missing alpha image. An image of another size than its `.thm` says keeps its own,
as in xrLC. Faces that pass light are left out of the GPU's scene.

The compilers differ in how a ray meets a face (`RayRules`) and in how a static point light fades:

| Rules     | Faces that stop a ray                     | An alpha texel lets through | Static point light                                |
| --------- | ----------------------------------------- | --------------------------- | ------------------------------------------------- |
| `LEVEL`   | either side, except the sample's own face | `1 - alpha²`                | times (1 / attenuation - falloff at the distance) |
| `DETAILS` | front only                                | `1 - alpha`                 | divided by its attenuation                        |
| `COVERS`  | front only                                | `1 - alpha`                 | none                                              |

## Checks

```bash
cargo test -p xray-level-compiler
```

The tests run no SDK compiler; comparisons with the SDK read the output of earlier runs. The GPU tests compare each GPU
path with the CPU on Vulkan, and on D3D12 with the checkout's `.sdks/dxc`. They skip a backend on which the machine has
no GPU that traces rays.
