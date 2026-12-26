# xrf-renderer-host

Parts that a program needs to host [xrf-renderer](../xrf-renderer/README.md): windows for its viewports, native
libraries, shader overrides, texture resolution, the name of the on-disk cache, and process activity. It has no
application shell, so the editor and other native hosts use the same parts.

## Windows

`unsafe { WindowHostBuilder::new(handle) }.build()` creates the `RenderWindowHost` of a native window:

| Platform | Handle     | Drawn into                                                                        |
| -------- | ---------- | --------------------------------------------------------------------------------- |
| Windows  | `HWND`     | A swapchain on the window itself; the client area is read every frame             |
| macOS    | `NSWindow` | The `CAMetalLayer` of an `XrfRendererView`, placed under the window's other views |
| Other    | —          | Nothing: `build` fails                                                            |

- `WindowHostBuilder::new` is unsafe: the handle must name a live window that stays alive until the render thread has
  handled the detach of every viewport drawn into it.
- On macOS, call `build` on the main thread; it fails on any other.
- No CI job runs the macOS host; it is checked by running the game.

A program that owns its window can use `HostedWindow::new(window)` instead. It wraps any window with a
`raw-window-handle` handle, for Win32 and AppKit, and keeps it alive while a host of it is held. Pass a clone of window
types that are cheap to clone, such as SDL's. On macOS, create it on the main thread.

Attach viewports with the host that `get_host` returns. To close the window, detach its viewports, wait for
`RenderQueue::wait_handled`, then drop the `HostedWindow` on the window's thread. Dropping it while a host is held leaks
the window and logs an error.

`OffscreenWindowHost::new(width, height)` is a window shown on no screen, for every platform. Its viewports are laid
out, drawn and captured as usual, without a display or a native window. `set_size` resizes it from the next frame. At
zero size it draws no frame, for a host that only captures.

## Libraries

`RendererLibraries::new(layout)` finds DXC and the DLSS runtimes in the install's `bin/`
([xrf-directories](../xrf-directories/README.md)) and nowhere else. A development build stages them into
`target/<profile>/bin/`. The renderer's pictures and tables are compiled into it.

## Shader overrides

`ShaderOverrides::read(&search, names)` reads the renderer's shader sources from `shaders\xrf` in a game tree, archives
included. Each file lies at the path of the module it replaces, and `names` lists the modules
(`EmbeddedShaders::list_names`). Pass the result to the renderer as `RenderCommand::ShaderOverrides`.

Files that match their embedded module, as the shipped sources do, are not counted as overrides. A file that matches no
module name is ignored, and one that is not UTF-8 is skipped with a warning.

## Textures

`TextureResolver::new(roots, scope, known)` resolves and reads a render source's texture references within its roots and
texture scope. References are resolved up front (`ResolvedTexture`, as a level does when it opens) or on first request.

- `read`, `read_sequence` and `get_stamp` take the [xrf-vfs](../xrf-vfs/README.md) host to search.
- `extend` adds references resolved elsewhere, such as those of a level's spawned models.
- `forget` makes the next read resolve a file again.

`get_texture_scope` returns the cache key of a texture. A texture in the shared tree, or found nowhere, has the key of
the roots alone (`get_shared_key`), so levels over one tree load it once. A texture beside the level has the level's own
key.

## Renderer cache

Every host passes the renderer the [xrf-cache](../xrf-cache/README.md) `AppCacheStore` named `RENDERER_CACHE_CLIENT`
(`renderer`) as its `DerivedDataCache`. It keeps the driver's compiled pipelines and the terrain heights that the
renderer integrates from bump maps.

## Process activity

`ProcessActivity::hold(reason)` keeps the process at full speed until it is dropped, for unwatched work whose results
are awaited, such as a game driven in a hidden window. On macOS it holds a user-initiated, latency-critical process
activity, so App Nap does not throttle timers and CPU. On other platforms it does nothing.

## Checks

```sh
cargo test --locked -p xrf-renderer-host
```
