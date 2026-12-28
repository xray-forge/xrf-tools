# xrf-editor

XRF Editor: the Tauri application that registers the plugin crates, opens the main window and runs until exit. The page
is the separate `@xrf/editor-ui` package in `packages/xrf-editor-ui`, which `tauri.conf.json` serves.

The crates are under `crates/`: shared infrastructure in `xrf-editor-core`, and each domain in an `xrf-editor-<domain>`
plugin crate.

## Startup

1. The log starts, and the worker pool and core's state are created.
2. The plugins are set up: `render` and `audio` first, since the domains use their state, then core's own plugins and
   every domain.
3. The transport server starts, and the main window is built at the geometry of the last run.

A failure before the window opens ends the process. A Windows release build has no console, so it shows the reason in a
message box.

The backend keeps its preferences, such as the window's geometry, in a store file in the application's data. The page
has its own storage.

## Commands

Each plugin crate declares its commands, routes and jobs in `ipc/domains.rs`. `build.rs` includes those files to declare
the inline plugins and their permissions, and the application joins the same lists at run time. A test build with
`typescript-bindings` writes the frontend's TypeScript mirrors from them.

## Build files

- `build.rs` also records the build information and sets the executable's icon by build kind. A DLSS build links what
  NGX's library needs and merges `tauri.dlss.conf.json`, which adds the DLSS runtime to the bundle.
- `tauri.conf.json` configures the application, and `tauri.windows.conf.json` and `tauri.macos.conf.json` add each
  system's libraries to the bundle.
- `capabilities/` has the window's permissions, `icons/` the icons of each build kind and `gen/` Tauri's generated
  schemas.
- `extensions/README.md` describes loading browser extensions into a debug build.

## Features

- `custom-protocol`: Tauri's feature for production builds, or when no dev server is set.
- `tracy`: zones, GPU zones and frame marks for a Tracy capture, built with the `tracy` profile.
- `dlss`: NVIDIA DLSS upscaling on Vulkan and D3D12, built against its SDK as `DEVELOPMENT.md` describes.
- `typescript-bindings`: every plugin crate's TypeScript mirrors and command bindings. A normal build leaves it off.

## Checks

Run `cargo test -p xrf-editor` from the repository root, or `cargo make check-editor` for every editor crate's tests and
Clippy. The tests set up every plugin over the state managed before it, check the declared inline plugins against the
registered ones, and cover the window's geometry.
