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

## IPC types

Settings, options, reports, captures and overlays cross IPC to the editor's page, and their docs are copied into the
generated TypeScript types. The types in `src/host/`, `src/model/`, `src/lighting/`, `src/camera/` and
`src/ui_overlay/` stay in Rust and are not mirrored.

- Mark a constant that the page uses for bounds or defaults with
  `#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]` ([xrf-ipc](../xrf-ipc/README.md)).
- Derive `SettingSchema` ([xrf-setting-schema](../xrf-setting-schema/README.md)) for a setting type. The page and the
  game's panel take the bounds of its fields from it.
- After changing a mirrored type, constant or setting, run `cargo make generate-typescript`.

The `typescript-bindings` feature derives the Specta types and registers the constants for these mirrors.

## Scene handles

The world names each item of a scene by a `ProxyHandle` over a marker type of this crate: `RenderSector`,
`RenderModel`, `RenderObject`, `RenderEmitter` or `RenderPlacedLight`. The markers have no values. The renderer keeps
the items themselves in its own types.

## Checks

```sh
cargo test --locked -p xrf-renderer-contract
cargo bench -p xrf-renderer-contract # cost of packing a spawned model
```
