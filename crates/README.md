# XRF Rust crates

Libraries used by the XRF CLI and editor. These packages are workspace members and are not published to crates.io.
Package names use hyphens (`xrf-ltx`); Rust imports use underscores (`xrf_ltx`). An `xray-*` crate reads, writes or
builds X-Ray's own files; every other crate is `xrf-*`. A test in [xrf-testing](xrf-testing/README.md) holds which may
use which. Each game format has a crate of its own, and a structure two formats share has one too: `xray-anm` and
`xray-ppe` both read `xray-animation-envelope`. Each README is also its crate's rustdoc page.

## Choose a crate

### Game file formats

| Crate                                                        | Purpose                                                                        |
| ------------------------------------------------------------ | ------------------------------------------------------------------------------ |
| [xray-animation-envelope](xray-animation-envelope/README.md) | Read, write, and evaluate the scalar animation envelopes ANM and PPE share     |
| [xray-anm](xray-anm/README.md)                               | Read and write object and camera motions (`.anm`, `.anm1`)                     |
| [xray-chunk](xray-chunk/README.md)                           | Read and write binary chunk framing and fields, the base of every format crate |
| [xray-editable-level](xray-editable-level/README.md)         | Read and write the Level Editor's `.level` scenes and their `.part` files      |
| [xray-editable-object](xray-editable-object/README.md)       | Read and write SDK `.object` editable objects, the source an OGF exports from  |
| [xray-efd](xray-efd/README.md)                               | Read and write `.efd` evaluation function data                                 |
| [xray-gamemtl](xray-gamemtl/README.md)                       | Read and write `gamemtl.xr` game materials and the pairs between them          |
| [xray-level](xray-level/README.md)                           | Read compiled levels, one module per file the game ships, and write companions |
| [xray-level-compiler](xray-level-compiler/README.md)         | Compile a built level in steps: geometry, details, AI map                      |
| [xray-level-rawdata](xray-level-rawdata/README.md)           | Decompile a level into a Level Editor scene, and build the scene back          |
| [xray-light-anim](xray-light-anim/README.md)                 | Read and write light animation libraries                                       |
| [xray-lzhuf](xray-lzhuf/README.md)                           | Compress and decompress X-Ray LZHUF payloads                                   |
| [xray-object-rawdata](xray-object-rawdata/README.md)         | Decompile OGFs, `.dm` and level visuals into SDK `.object` files and back      |
| [xray-ogf](xray-ogf/README.md)                               | Read OGF visuals and patch them in place                                       |
| [xray-omf](xray-omf/README.md)                               | Read and write `.omf` motion libraries                                         |
| [xray-particles](xray-particles/README.md)                   | Read, write and edit `particles.xr` effects, groups, and their actions         |
| [xray-ppe](xray-ppe/README.md)                               | Read, write and evaluate animated post-process effects (`.ppe`)                |
| [xray-skeleton](xray-skeleton/README.md)                     | Skeleton motions and bone physics two formats share                            |
| [xray-sound](xray-sound/README.md)                           | Read and edit X-Ray's sound parameters and `senvironment.xr`                   |
| [xray-spawn](xray-spawn/README.md)                           | Read and write spawn sets, alife records, graphs, patrols, and artefact points |
| [xray-spawn-builder](xray-spawn-builder/README.md)           | Build a game's game spawn from its levels, as xrAI `-s` does                   |
| [xray-thm](xray-thm/README.md)                               | Read and write `.thm` texture descriptors, bump pairs and SDK thumbnails       |
| [xrf-dds](xrf-dds/README.md)                                 | Decode, encode, and compare DDS textures and mipmaps                           |
| [xrf-lz4](xrf-lz4/README.md)                                 | Compress and decompress LZ4 blocks                                             |
| [xrf-lz77](xrf-lz77/README.md)                               | Find and copy the repeated bytes the archive codecs build on                   |
| [xrf-lzo](xrf-lzo/README.md)                                 | Compress and decompress an archive's LZO entries                               |
| [xrf-particles](xrf-particles/README.md)                     | Simulate particle effects and groups as the engine does                        |
| [xrf-sound](xrf-sound/README.md)                             | Read and rewrite Ogg/Vorbis headers and comments, decode them, WAV and FLAC    |

### Archives and the virtual file system

| Crate                                            | Purpose                                                                         |
| ------------------------------------------------ | ------------------------------------------------------------------------------- |
| [xray-archive](xray-archive/README.md)           | Read, unpack and write the engine's `.db` and `.xdb` volumes                    |
| [xrf-archive](xrf-archive/README.md)             | Open sets of `.db`, `.xdb` and `.xrfdb` volumes, and write `.xrfdb` ones        |
| [xrf-archive-pack](xrf-archive-pack/README.md)   | Pack, extract, and patch archive volumes or extract mounted assets              |
| [xrf-archive-stats](xrf-archive-stats/README.md) | Break an archive subject down by extension, directory, size, volume, and origin |
| [xrf-extension](xrf-extension/README.md)         | Split file extensions and name the ones X-Ray game data ships                   |
| [xrf-vfs](xrf-vfs/README.md)                     | Mount loose files and archives in engine lookup order                           |

### Configs, scripts, and text

| Crate                                            | Purpose                                                                       |
| ------------------------------------------------ | ----------------------------------------------------------------------------- |
| [xray-shaders](xray-shaders/README.md)           | Parse shader scripts and resolve source imports                               |
| [xrf-definition](xrf-definition/README.md)       | Read definition files, merge the layers that patch them, and check them       |
| [xrf-dialog](xrf-dialog/README.md)               | Read dialog trees, source ranges, and translated phrases                      |
| [xrf-dltx](xrf-dltx/README.md)                   | Resolve the extended engine's DLTX patch dialect                              |
| [xrf-engine-target](xrf-engine-target/README.md) | Name which engine a game data tree targets: vanilla or extended               |
| [xrf-environment](xrf-environment/README.md)     | Read weather, suns, thunderbolts and ambients as the target engine reads them |
| [xrf-externs](xrf-externs/README.md)             | Extract TypeScript extern contracts and render documentation                  |
| [xrf-ini](xrf-ini/README.md)                     | Read and write INI files, plain or by the conventions a caller sets           |
| [xrf-ltx](xrf-ltx/README.md)                     | Parse, resolve and format LTX configs, with no VFS                            |
| [xrf-ltx-inspect](xrf-ltx-inspect/README.md)     | Produce config browser records and anchored findings                          |
| [xrf-ltx-project](xrf-ltx-project/README.md)     | Read an LTX config tree through the VFS, and verify and format it             |
| [xrf-ltx-schema](xrf-ltx-schema/README.md)       | Read and write schemas of LTX sections and definitions, and check values      |
| [xrf-lua](xrf-lua/README.md)                     | Check LuaJIT syntax and inspect method calls                                  |
| [xrf-translation](xrf-translation/README.md)     | Import, edit, build, and verify translations                                  |
| [xrf-typescript](xrf-typescript/README.md)       | Parse TypeScript and resolve project symbols                                  |
| [xrf-xml](xrf-xml/README.md)                     | Parse XML, retain source ranges, and escape values written by hand            |

### Game data, assets, and verification

| Crate                                                          | Purpose                                                     |
| -------------------------------------------------------------- | ----------------------------------------------------------- |
| [xray-asset-pipeline](xray-asset-pipeline/README.md)           | Decompile a whole gamedata into rawdata and compile it back |
| [xray-gamedata](xray-gamedata/README.md)                       | Validate assembled game data and asset references           |
| [xray-texture-build](xray-texture-build/README.md)             | Build a texture as its `.thm` says, and describe a DDS      |
| [xrf-character](xrf-character/README.md)                       | Read NPC profiles and specific characters                   |
| [xrf-icon-renderer](xrf-icon-renderer/README.md)               | Draw inventory icons from models, with no window            |
| [xrf-item](xrf-item/README.md)                                 | Read inventory items: their sort, icon, model and addons    |
| [xrf-level-source](xrf-level-source/README.md)                 | Open a compiled level for a host as data, part by part      |
| [xrf-material](xrf-material/README.md)                         | Say how a surface is drawn, free of any file format         |
| [xrf-material-xray-import](xrf-material-xray-import/README.md) | Describe X-Ray's surfaces, and read them as materials       |
| [xrf-mesh](xrf-mesh/README.md)                                 | Hold the surfaces of a model, each with a material's name   |
| [xrf-mesh-xray-import](xrf-mesh-xray-import/README.md)         | Read the geometry of X-Ray's models into `xrf-mesh`         |
| [xrf-model-definition](xrf-model-definition/README.md)         | Write the LTX of a model, its rig and its clip sets         |
| [xrf-model-gltf-import](xrf-model-gltf-import/README.md)       | Read authored glTF models into the types the game draws     |
| [xrf-model-xray-import](xrf-model-xray-import/README.md)       | Turn X-Ray models into glTF ones that Blender opens         |
| [xrf-object-visual](xrf-object-visual/README.md)               | Compile SDK `.object` files into models a renderer draws    |
| [xrf-skeleton](xrf-skeleton/README.md)                         | Hold skeletons, hit shapes, joints and clips, of any file   |
| [xrf-skeleton-xray-import](xrf-skeleton-xray-import/README.md) | Read X-Ray's bones and motions into `xrf-skeleton`          |
| [xrf-sound-definition](xrf-sound-definition/README.md)         | Read, write and find the settings of sounds by their path   |
| [xrf-sound-xray-import](xrf-sound-xray-import/README.md)       | Read X-Ray's sound settings and write the rules for them    |
| [xrf-sprite](xrf-sprite/README.md)                             | Pack, unpack and check UI and inventory sprite sheets       |
| [xrf-texture](xrf-texture/README.md)                           | Build textures and bump pairs, and measure textures         |
| [xrf-visual](xrf-visual/README.md)                             | Prepare OGF geometry and animation data for viewers         |
| [xrf-weapon](xrf-weapon/README.md)                             | Read the addons a weapon takes and the bones that show them |

### Rendering

| Crate                                                          | Purpose                                                                      |
| -------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| [xrf-dlss](xrf-dlss/README.md)                                 | NVIDIA DLSS for the renderer's views; without the `sdk` feature, none        |
| [xrf-level-map-renderer](xrf-level-map-renderer/README.md)     | Plan a map of a level from above, receive its tiles and encode its picture   |
| [xrf-level-presentation](xrf-level-presentation/README.md)     | Draw and play an opened level: its render source, sound, objects and helpers |
| [xrf-reflex](xrf-reflex/README.md)                             | NVIDIA Reflex Low Latency for the renderer's D3D12 or Vulkan device          |
| [xrf-renderer](xrf-renderer/README.md)                         | Draw viewports into the application's windows on one GPU and render thread   |
| [xrf-renderer-contract](xrf-renderer-contract/README.md)       | What the renderer is told and tells back: settings, reports, host traits     |
| [xrf-renderer-core](xrf-renderer-core/README.md)               | The frame graph and wgpu-level core a renderer builds on, format-agnostic    |
| [xrf-renderer-derive](xrf-renderer-derive/README.md)           | The derives `xrf-renderer-core` re-exports                                   |
| [xrf-renderer-features](xrf-renderer-features/README.md)       | The renderer's techniques, their passes and shaders                          |
| [xrf-renderer-host](xrf-renderer-host/README.md)               | Window hosts, native libraries and texture resolution for a renderer's host  |
| [xrf-renderer-offscreen](xrf-renderer-offscreen/README.md)     | Run the renderer over a world with no window, for captures                   |
| [xrf-renderer-scene](xrf-renderer-scene/README.md)             | The renderer's GPU device and a level's content on it                        |
| [xrf-renderer-xray-import](xrf-renderer-xray-import/README.md) | Read a level's sectors and its grass for the renderer                        |
| [xrf-world](xrf-world/README.md)                               | Run what moves in a level each frame and hand it to the renderer             |

### Sound

| Crate                                        | Purpose                                                                  |
| -------------------------------------------- | ------------------------------------------------------------------------ |
| [xrf-audio](xrf-audio/README.md)             | Play sounds through a lock-free mixer of preallocated voices on a device |
| [xrf-audio-scene](xrf-audio-scene/README.md) | Describe a scene's sound to the audio thread without its device          |

### Frontend bindings

| Crate                                              | Purpose                                                                            |
| -------------------------------------------------- | ---------------------------------------------------------------------------------- |
| [xrf-ipc](xrf-ipc/README.md)                       | Mark a constant for the frontend's generated bindings where it is declared         |
| [xrf-ipc-derive](xrf-ipc-derive/README.md)         | The `#[constant]` attribute `xrf-ipc` re-exports                                   |
| [xrf-ipc-typescript](xrf-ipc-typescript/README.md) | Generate the frontend's TypeScript mirror of a Tauri command surface and its types |

### Shared infrastructure

| Crate                                                            | Purpose                                                                |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| [xrf-bench](xrf-bench/README.md)                                 | Share the benches' runner, template and generated inputs               |
| [xrf-build-info](xrf-build-info/README.md)                       | Record and expose binary build provenance                              |
| [xrf-bytes](xrf-bytes/README.md)                                 | Read and write little-endian numbers, and bound a file's counts        |
| [xrf-cache](xrf-cache/README.md)                                 | Keep application caches on disk, pruned by age and size                |
| [xrf-collections](xrf-collections/README.md)                     | Share the workspace's maps, sets, queues and their hasher              |
| [xrf-cpu-check](xrf-cpu-check/README.md)                         | Tell a user whose processor is too old for the build                   |
| [xrf-crash](xrf-crash/README.md)                                 | Write a minidump of a crashing program from a process of its own       |
| [xrf-directories](xrf-directories/README.md)                     | Resolve an application's data and log directories                      |
| [xrf-enum-derive](xrf-enum-derive/README.md)                     | Derive text and the variant list for fieldless enums                   |
| [xrf-env-flags](xrf-env-flags/README.md)                         | Declare and read every environment variable the workspace honours      |
| [xrf-error](xrf-error/README.md)                                 | Share typed errors and results                                         |
| [xrf-fs](xrf-fs/README.md)                                       | Read at an offset, check host paths taken from data, and publish files |
| [xrf-game-wire](xrf-game-wire/README.md)                         | Share the native game's control protocol with its MCP bridge           |
| [xrf-geometry](xrf-geometry/README.md)                           | Trace rays and boxes against triangles as the engine's CDB does        |
| [xrf-gltf](xrf-gltf/README.md)                                   | Write and read glTF 2.0 files, the format models are edited in         |
| [xrf-hash](xrf-hash/README.md)                                   | Compute every hash the workspace uses: content keys, CRC-32, FNV-1a    |
| [xrf-image](xrf-image/README.md)                                 | Read, write and scale pictures as RGBA pixels, PNG and TGA included    |
| [xrf-job](xrf-job/README.md)                                     | Report progress, request cancellation, and plan worker limits          |
| [xrf-logging](xrf-logging/README.md)                             | Log to the console and per-run log files                               |
| [xrf-machine-info](xrf-machine-info/README.md)                   | Read the facts of the machine an application runs on                   |
| [xrf-math](xrf-math/README.md)                                   | Vectors, matrices and shapes in the engine's layout                    |
| [xrf-minidump](xrf-minidump/README.md)                           | Name the calls on the stacks of a minidump                             |
| [xrf-navigation-mesh](xrf-navigation-mesh/README.md)             | Build the polygons creatures walk on from a level's walkable cells     |
| [xrf-output](xrf-output/README.md)                               | Route live messages and ordered worker output                          |
| [xrf-physics](xrf-physics/README.md)                             | Run game physics on Jolt: level collision, characters, obstacles       |
| [xrf-process](xrf-process/README.md)                             | Read running processes and load native libraries, on every system      |
| [xrf-profiler](xrf-profiler/README.md)                           | Start the Tracy client a profiling build streams its zones to          |
| [xrf-random](xrf-random/README.md)                               | Generate repeatable random numbers for simulations                     |
| [xrf-report](xrf-report/README.md)                               | Finalize checks and findings into deterministic reports                |
| [xrf-session](xrf-session/README.md)                             | Keep immutable snapshots of values opened from game data               |
| [xrf-setting-schema](xrf-setting-schema/README.md)               | Describe settings once, beside the fields that hold them               |
| [xrf-setting-schema-derive](xrf-setting-schema-derive/README.md) | The `SettingSchema` derive `xrf-setting-schema` re-exports             |
| [xrf-streaming](xrf-streaming/README.md)                         | Run background loads on one shared pool, ordered by priority           |
| [xrf-terminal](xrf-terminal/README.md)                           | Write a program's messages to its standard streams                     |
| [xrf-testing](xrf-testing/README.md)                             | Share test resources and assertions                                    |
| [xrf-text](xrf-text/README.md)                                   | Read and write text: code pages, line endings, natural order, masks    |
| [xrf-units](xrf-units/README.md)                                 | Durations, byte sizes and the wall clock, formatted as the UI does     |

## Develop

Follow the repository's [build prerequisites](../README.md#build-from-source). From the repository root, replace
`xrf-ltx` below with the package being changed:

```sh
cargo doc --locked -p xrf-ltx --no-deps --open
cargo test --locked -p xrf-ltx
```

Inside this workspace, depend on a library with `xrf-ltx = { workspace = true }`. Crate READMEs point to the public
entry points; generated Rust docs provide signatures and detailed contracts. See
[development commands](../DEVELOPMENT.md) for workspace checks.
