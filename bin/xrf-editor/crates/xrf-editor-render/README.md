# xrf-editor-render

Native viewports of XRF Editor: `xrf-renderer` draws them into the application's windows, under their webviews. The
crate owns the renderer, the world it draws, the show of each viewport, frame captures and texture reloads. It knows no
domain: plugins such as `xrf-editor-levels`, `xrf-editor-visuals` and `xrf-editor-textures` pass their own render source
to its units.

## Units

`RenderPlugin` is set up before every other plugin, since the domain plugins use the units it manages:

| Unit              | Role                                                                                                  |
| ----------------- | ----------------------------------------------------------------------------------------------------- |
| `Renderer`        | Sends commands to the render thread and waits for its answers; its loaders use the application's pool |
| `WorldState`      | The drawn world, steered by the camera, weather and show commands                                     |
| `RenderViewports` | The viewports of each window and the renderer retains of their pages                                  |
| `ViewportShows`   | Tickets that keep a slow show from replacing a later one                                              |
| `TextureReloads`  | Reloads drawn textures when files under the shown roots change                                        |

To show a document, take a ticket with `ViewportShows::ask` before preparing it, then pass the source and the ticket to
`ViewportShows::show`.

The window hosts (Win32 and macOS), the native libraries, the derived data cache and the resolution of texture
references come from `xrf-renderer-host`.

## Lifetime

- A window's viewports detach when a page starts loading over them or the window closes.
- A closing window stays open until the renderer releases it.
- The renderer stops when the application exits.

The `render` domain runs no jobs.

## Checks

Run `cargo test -p xrf-editor-render` from the repository root.
