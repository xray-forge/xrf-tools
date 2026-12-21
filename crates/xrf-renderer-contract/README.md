# xrf-renderer-contract

What [xrf-renderer](../xrf-renderer/README.md) is told and tells back: settings, view options, reports, the traits a
host implements, and the level content handed to a scene. A crate that only names these depends on this one, not on the
renderer and what it draws with.

It starts no GPU and compiles no shader. A window is handed over as a `wgpu` surface target, so it depends on `wgpu`
and on the handle types of [xrf-renderer-core](../xrf-renderer-core/README.md), but nothing here draws.

| Location                                                         | Holds                                                                           |
| ---------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `src/settings/`, `src/feature/`, `src/view/`, `src/viewport/`    | What the page or the game asks for: settings, a view's options, its output      |
| `src/report/`, `src/capture/`, `src/overlay/`, `src/ui_overlay/` | What comes back, captures, and what is drawn over a view                        |
| `src/host/`                                                      | The traits a host implements, a level's content, and the updates of a scene     |
| `src/model/`                                                     | A spawned model packed into the scene's vertex layout on the host's own loaders |
| `src/lighting/`, `src/camera/`                                   | The weather's light and wind, and the camera, as values the world computes      |

The worker pool and load queue a host hands the renderer are [xrf-streaming](../xrf-streaming/README.md)'s. Each scene's
frame carries the workers of its level's handle (`RenderSceneFrame::workers`): the renderer stages the scene's sectors
and loads its textures under them, so they run at the level's priority, and a level let go drops what it queued.

## Across IPC

Settings, options, reports, captures and overlays cross IPC to the editor's page. What `src/host/`, `src/model/`,
`src/lighting/`, `src/camera/` and `src/ui_overlay/` hold never does and is not mirrored.

- Values the page uses for bounds or defaults are marked with
  `#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]` where declared ([xrf-ipc](../xrf-ipc/README.md)).
- A setting type derives `SettingSchema` ([xrf-setting-schema](../xrf-setting-schema/README.md)), which gives the
  page and the game's panel its fields' bounds.
- After changing either, regenerate the frontend mirrors with `cargo make generate-typescript`.

## Scene handles

What a scene holds is named by `ProxyHandle`s the world gives out, each over a marker of this crate (`RenderSector`,
`RenderModel`, `RenderObject`, `RenderEmitter`, `RenderPlacedLight`). The markers are never made: the renderer keeps
what they stand for in types of its own.

## Features

| Feature               | Effect                                                                         |
| --------------------- | ------------------------------------------------------------------------------ |
| `typescript-bindings` | Derives its Specta types and registers its constants for the generated mirrors |

## Checks

Run `cargo test --locked -p xrf-renderer-contract`, and `cargo bench -p xrf-renderer-contract` for what packing a
spawned model costs.
