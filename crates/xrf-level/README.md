# xrf-level

Reads and writes the files of a compiled X-Ray level: what xrLC and the Level Editor leave in a `levels\<name>\`
directory.

Each file the game ships has a module named after it: `level` is the render bundle, `geom` its geometry, and the rest
are the files beside them.

The crate handles formats only:

- [xrf-vfs](../xrf-vfs/README.md) finds a level's files across loose trees and archives.
- `xrf-visual` packs what a renderer draws.
- Level visuals are OGF, read through [xrf-ogf](../xrf-ogf/README.md)'s chunk types.
- `level.spawn` is read by [xrf-spawn](../xrf-spawn/README.md) as `LevelSpawnFile`.

## Read a level

```rust,no_run
use std::path::PathBuf;

use xrf_level::{LevelFile, LevelGeomFile, LevelVisualsChunk};

# fn main() -> xrf_error::XrfResult {
let directory: PathBuf = PathBuf::from("C:\\Games\\STALKER\\gamedata\\levels\\jupiter");

let level: LevelFile = LevelFile::read_from_path(&directory.join("level"))?;
let visuals: Option<LevelVisualsChunk> =
  LevelFile::read_visuals_from_path(&directory.join("level"))?;
let geometry: LevelGeomFile = LevelGeomFile::read_from_path(&directory.join("level.geom"))?;

println!(
  "xrLC {}: {} sectors, {} visuals, {} vertices",
  level.header.xrlc_version,
  level.sectors.as_ref().map_or(0, |it| it.sectors.len()),
  visuals.as_ref().map_or(0, |it| it.visuals.len()),
  geometry.get_vertices_count()
);

if level.shaders.is_none() {
  eprintln!("the shader table is absent: the engine refuses to load this level");
}
# Ok(())
# }
```

Every file type has the same entry points:

- `read_from_path`, `read_from_file`, `read_from_chunk` over any chunk source;
- for most, `read_from_bytes`, for a level read from an archive;
- `FILE_NAME`, the file it reads;
- `write`, filling a `ChunkWriter`'s `buffer`, where a writer exists.

Most files are chunk trees; `level.cform`, `level.ai` and `level.fog_vol` are flat.

## Files

| File                        | Type                 | Reads                                                 | Writer |
| --------------------------- | -------------------- | ----------------------------------------------------- | ------ |
| `level`                     | `LevelFile`          | Header, shader table, sectors, portals, lights, glows | No     |
| `level`                     | `LevelVisualsChunk`  | The visuals run, through `LevelFile::read_visuals_*`  | No     |
| `level.geom`, `level.geomx` | `LevelGeomFile`      | Buffer declarations and counts, slide windows         | No     |
| `level.geom`, `level.geomx` | `LevelGeomSource`    | The same, plus the vertices and indices of a range    | No     |
| `level.cform`               | `LevelCformFile`     | The 36-byte header; geometry or face materials        | Yes    |
| `level.ai`                  | `LevelAiFile`        | The 56-byte header; with `LevelAiNodes`, every node   | Yes    |
| `level.details`             | `LevelDetailsFile`   | Detail object library and planting grid               | Yes    |
| `.dm`                       | `DetailModel`        | One detail object, also a library entry               | Yes    |
| `level.hom`                 | `LevelHomFile`       | Hierarchical occlusion mesh                           | Yes    |
| `level.som`                 | `LevelSomFile`       | Sound occlusion mesh                                  | Yes    |
| `level.snd_env`             | `LevelSndEnvFile`    | Sound environment volumes                             | Yes    |
| `level.env_mod`             | `LevelEnvModFile`    | Local weather modifiers                               | Yes    |
| `level.fog_vol`             | `LevelFogVolFile`    | Volumetric fog bodies                                 | Yes    |
| `level.ps_static`           | `LevelPsStaticFile`  | Placed particle effects                               | Yes    |
| `level.snd_static`          | `LevelSndStaticFile` | Placed sounds                                         | Yes    |
| `level.game`                | `LevelGameFile`      | Patrol paths and respawn points                       | Yes    |
| `build.lights`              | `LevelLightsFile`    | The compiler's light list                             | Yes    |
| `level.wallmarks`           | `LevelWallmarksFile` | Editor-only baked decals                              | Yes    |
| `build.prj`                 | `BuildPrjFile`       | The scene the Level Editor hands xrLC                 | Yes    |
| `build.aimap`               | `BuildAimapFile`     | The AI map the Level Editor hands xrAI                | Yes    |
| `build.cform`               | `BuildCformFile`     | The collision form xrLC leaves for xrAI               | Yes    |

`build.prj`, `build.aimap` and `build.cform` are compiler inputs no game loads. The Level Editor writes the first two,
xrLC the third, and xrCompress leaves all three out of archives.

A compiler writes `level` from a `LevelRecord` and `level.geom` from a `LevelGeomBuffers`, which also reads the file
with every buffer's bytes.

## How a level fits together

- A sector names one root visual.
- A hierarchy visual names its children by index in the visuals run.
- A drawable visual has no vertices of its own, only an `OgfGeometryContainerChunk` naming a buffer and range in
  `level.geom` (and, for its fast path, `level.geomx`).

`LevelGeomSource::read_vertices` and `read_indices` read such a range and refuse one that reaches past its buffer.

## Contracts

- `LevelFile` reports a missing shader table, which the engine refuses, as `shaders: None` rather than as an error. The
  visuals are read separately because they are most of the bundle.
- `LevelVisual::lod`, `swi` and `swi_container` hold their own read results, so a malformed one costs only that part of
  that visual.
- `LevelGeomFile` skips the buffers' contents, since a median `level.geom` is 45 MB. The plain reads of `level.cform`
  and `level.ai` stop at the header, 36 or 56 bytes of a file of up to 191 MB.
- `LevelAiNodes` keeps the nodes packed and decodes them one at a time, in any layout the engine loads (versions 8
  to 13). The `level.ai` GUID is the graph identity a spawn set carries.
- `LevelCformGeometry` builds a tracer for the engine's ray and box queries, tells which points are under open sky, and
  hashes its values into a cache key.
- `LevelSurfaceMaterials::survey` finds the game materials under each shader table entry's surfaces, which the compiled
  level does not record. Zaton's 917 entries take about two seconds.
- Counts read from a file are checked against the bytes remaining before anything is reserved, and a chunk of records is
  refused unless it holds whole ones.

## Byte-for-byte writers

Every file marked `Yes` reads and writes back byte for byte. Each, the body of `level.cform` aside, was checked against
every shipped file in the reference game trees, and the compiler inputs against the one available sample of each. The
tests pin the round trip on built fixtures.

The writers follow the shipped files where a format's own documentation gives another order. Do not reorder them: a file
that parses back fine can still differ on every byte.

- `level.details` writes objects, grid, then header.
- A patrol path's chunks are 1, 5, 2, 3.
- `build.prj` writes its smoothing groups after the faces.
- `build.lights` keeps a chunk that is not whole light records as is.
- `level.env_mod` and `level.ps_static` tell a version chunk from a first record by its size, as the engine does.
- Compiler inputs keep their padding, unused slots and the stale bytes after a name's terminator.

```rust
use xrf_chunk::ChunkWriter;
use xrf_level::LevelHomFile;

# fn main() -> xrf_error::XrfResult {
let mesh: LevelHomFile = LevelHomFile {
  version: LevelHomFile::CURRENT_VERSION,
  polygons: Vec::new(),
};
let mut writer: ChunkWriter = ChunkWriter::new();

mesh.write(&mut writer)?;

assert_eq!(LevelHomFile::read_from_bytes(writer.buffer.clone())?, mesh);
# Ok(())
# }
```

## Two compiles of one level

`LevelAiComparer`, `LevelCformComparer` and `LevelDetailsComparer` describe how a compiled file differs from another
compile's. They ignore what two compiles of one scene differ by: a node's cover where a ray grazes an edge, the cuts
between merged faces, a light's last step.

## Checks

Run `cargo test --locked -p xrf-level` from the repository root. The `fixtures` feature exports a generated floor,
collision form and detail grid of any size, for the benches of this crate and its dependants.

Sources: the [level bundle](src/level/level_file.rs), [render geometry](src/geom/level_geom_file.rs),
[geometry ranges](src/geom/level_geom_source.rs), [detail library](src/details/level_details_file.rs), and
[public exports](src/lib.rs).
