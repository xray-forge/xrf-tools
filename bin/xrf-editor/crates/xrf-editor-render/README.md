# xrf-editor-render

Native viewports `xrf-renderer` draws into XRF Editor's windows, under their webviews: the renderer,
the world it draws, what each viewport shows, the hosting windows, captures and texture reloads. It knows no domain: a
domain plugin such as `xrf-editor-levels`, `xrf-editor-visuals` or `xrf-editor-textures` hands its own render source to
these units.

## Layout

- `renderer/`: `Renderer`, each call a command on the render thread's queue and each viewport question answered through
  `RenderAnswer` on a blocking thread of its own; and `RenderPickRequest`, the request a pick takes. The renderer bundle
  and pipeline cache directory are `xrf-renderer-host`'s `PackagedRenderResources` and `DiskCacheStore`.
- `world/`: `WorldState`, the drawn world, steered by the camera, weather and show commands.
- `viewport/`: the viewports in each window (`RenderViewports`), what each was last asked to show (`ViewportShows`),
  the window each draws into and the events a viewport sends its page. Native window hosts (Win32 and macOS) come from
  `xrf-renderer-host`'s `WindowHostBuilder`.
- `texture/`: drawn textures kept current with their files (`TextureReloads`) by watching the shown roots. Texture
  reference resolution is `xrf-renderer-host`'s `TextureResolver`.
- `capture/`: frames read back and written to PNG files, and how a many-shot capture names itself and ends; used by the
  level plugin's map and cubemap captures.
- `commands/`: one adapter per command, grouped by what it addresses:
  - `viewport/`: attach, detach, layout and capture.
  - `view/`: view options, overlays and selection.
  - `renderer/`: configuration, the clock, backends, libraries and profiling marks.
  - `queries/`: picks and descriptions of the frame, loads, textures, problems and surfaces.
  - `camera/`: the camera, input and model posing.
  - `world/`: weather and effect playback, and world toggles.
- `plugin` and `ipc`: `RenderPlugin` and its command domain.
- `tests/`: the crate's tests.

## In the application

`RenderPlugin` is set up before every other plugin, since the domain plugins take the units it manages: `Renderer`
(its loaders on the application's pool), `WorldState`, `ViewportShows`, `RenderViewports` and `TextureReloads`.

- A window's viewports detach when a page starts loading over them or the window closes.
- A closing window stays open until the renderer lets go of it.
- The renderer stops when the application exits.

The `render` domain runs no jobs.

## Checks

Run `cargo test -p xrf-editor-render` from the repository root.
