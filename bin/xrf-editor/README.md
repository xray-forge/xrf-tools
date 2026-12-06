# xrf-editor

XRF Editor: the Tauri binary that registers the plugin crates, opens the main window and runs until exit. Its crates
live under `crates/`: shared infrastructure in `xrf-editor-core`, each domain in an `xrf-editor-<domain>` plugin crate.
The page is the separate `@xrf/editor-ui` package in `packages/xrf-editor-ui`, which `tauri.conf.json` serves.

## Layout

- `application`: the composition root. It starts the log and the startup log, builds the worker pool, manages core's
  state, registers the plugins, then starts the transport server and builds the main window. A failure before the
  window ends the process; a Windows release build, having no console, shows why in a message box.
- `plugins`: the registered plugins in setup order: `render` first, since the domain plugins take its units, then
  core's plugins and every domain.
- `ipc`: the command surface joined from every plugin crate's `ipc/domains.rs`. `registry` joins their transport routes
  and holds the declarations `build.rs` includes; `bindings` writes the frontend's TypeScript mirrors, only in a test
  build with `typescript-bindings`.
- `window`: building the main window, the geometry it reopens at, the reveal that shows it when the page does not, its
  build kind and the browser extensions a debug build loads.
- `preferences`: the backend's store file in the application's data, holding the main window's geometry. The page keeps
  its own storage.

Beside `src/`:

- `build.rs` declares the inline plugins and their permissions from every `domains.rs`, records the build information
  and sets the icon by build kind. A DLSS build also links what NGX's library needs and merges `tauri.dlss.conf.json`,
  which adds the DLSS runtime to the renderer's bundle.
- `tauri.conf.json` configures the application; `tauri.windows.conf.json` adds to it on Windows.
- `capabilities/` holds the window's permissions, `icons/` each build kind's icons and `gen/` Tauri's generated schemas.
- `extensions/README.md` covers loading browser extensions into a debug build.

## Features

- `custom-protocol`: Tauri's feature for production builds, or when no dev server is set.
- `tracy`: zones, GPU zones and frame marks for a Tracy capture, built with the `tracy` profile.
- `dlss`: NVIDIA DLSS upscaling on Vulkan and D3D12, built against its SDK as `DEVELOPMENT.md` sets it up.
- `typescript-bindings`: emits every plugin crate's TypeScript mirrors and command bindings. A normal build leaves it
  off.

## Checks

Run `cargo test -p xrf-editor` from the repository root, or `cargo make check-editor` for every editor crate's tests and
Clippy. The tests set up every plugin over the state managed before it, check the declared inline plugins against the
registered ones, and cover the window's geometry.
