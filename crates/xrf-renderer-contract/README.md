# xrf-renderer-contract

Types that a program shares with [xrf-renderer](../xrf-renderer/README.md): settings, view options, reports, captures,
the traits a host implements, and the level content a scene is given. A crate that only needs these types depends on
this one instead of the whole renderer.

It starts no GPU and compiles no shader. It depends on `wgpu` for the surface target of a window, and on
[xrf-renderer-core](../xrf-renderer-core/README.md) for handle types.

## Loading

A host gives the renderer an [xrf-streaming](../xrf-streaming/README.md) worker pool and load queue. Each scene frame
carries the workers of its level's load handle (`RenderSceneFrame::workers`), which stage sectors and load textures.
These loads run at the level's priority, and a released level drops its queued ones.

## What a scene is made of

The renderer reads no file of a game. The application fills these types, in code or with an importer, and
[xrf-world](../xrf-world/README.md) hands them over in the updates of a `RenderSceneFrame`. Each is optional. The frame
lists the kinds still to come (`RenderStreamingProgress::pending`), and the scene is ready once none is left and it has
taken in what was sent. A skeleton stays with the world, which sends the renderer its poses. The weather comes with each
view, in `RenderViewFrame`.

| Content                  | Type                   |
| ------------------------ | ---------------------- |
| How a surface is drawn   | `Material`             |
| A part of a level        | `StaticSector`         |
| The grass of a level     | `RenderSceneGrass`     |
| The AI map of a level    | `RenderLevelAiMap`     |
| A model                  | `StaticModel`          |
| A light                  | `RenderLight`          |
| The particles of a level | `RenderSceneParticles` |

- `Material` belongs to [xrf-material](../xrf-material/README.md); the other types are this crate's. A sector's surface
  names its material by an index into the list that the level's sectors share. Models and particles carry their own.
- A vertex of a sector or a model is the 8 words of `VertexLayout`, and a grass slot the 32 bytes of `RenderGrassSlot`.
  Both go to the GPU as they are.
- `RenderSceneUpdate::SetLight` places a light or moves it for good. `RenderSceneFrame::light_states` changes one for a
  single frame, as a flicker or a light that is out.
- The application simulates its particles behind `RenderParticleSimulation`, in a way of its own. The renderer calls it
  once a frame, on a worker, with the views that draw particles, and gets those they may see. Each effect names its
  `RenderParticleSprite` by an index.

## IPC types

Settings, options, reports, captures and overlays cross IPC to the editor's page, and their docs are copied into the
generated TypeScript types. The types in `src/host/`, `src/model/`, `src/lighting/`, `src/camera/` and
`src/ui_overlay/` stay in Rust and are not mirrored.

- Mark a constant that the page uses for bounds or defaults with
  `#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]` ([xrf-ipc](../xrf-ipc/README.md)).
- Derive `SettingSchema` ([xrf-setting-schema](../xrf-setting-schema/README.md)) for a setting type. The page and the
  settings panels take the bounds of its fields from it.
- After changing a mirrored type, constant or setting, run `cargo make generate-typescript`.

The `typescript-bindings` feature derives the Specta types and registers the constants for these mirrors.

## Scene handles

The world names each item of a scene by a `ProxyHandle` over a marker type of this crate: `RenderSector`,
`RenderModel`, `RenderObject` or `RenderPlacedLight`. The markers have no values. The renderer keeps
the items themselves in its own types.

## Checks

Run `cargo test --locked -p xrf-renderer-contract` from the repository root.
