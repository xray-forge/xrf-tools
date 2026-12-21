# xrf-renderer-host

Host-side pieces for [xrf-renderer](../xrf-renderer/README.md): window hosts for viewports, the native libraries the
renderer loads, a game tree's shader overrides, texture resolution, the name of the renderer's on-disk cache, and
process activity. It has no application shell, so the editor and other native hosts build their renderer from the same
pieces.

## Windows

`unsafe { WindowHostBuilder::new(handle) }.build()` creates the `RenderWindowHost` for a native window handle:

| Platform | Handle     | Host                                                                               |
| -------- | ---------- | ---------------------------------------------------------------------------------- |
| Windows  | The `HWND` | `Win32WindowHost`: swapchain on the window itself, client area read per frame      |
| macOS    | `NSWindow` | `MacosWindowHost`: `CAMetalLayer` of an `XrfRendererView` placed under the content |
| Other    | —          | None: `build` fails                                                                |

- The macOS host must be built on the main thread; `build` fails elsewhere.
- `WindowHostBuilder::new` is unsafe: the caller guarantees the handle names a live window that stays alive until the
  render thread has handled the detach of every viewport drawn into it.
- No CI job runs the macOS host; it is checked by running the game.

Hosts that own their window can use `HostedWindow::new(window)` instead, which wraps any window with a
`raw-window-handle` handle and keeps it alive while any host is held. `get_host` returns the host for its viewports.
To close it, detach its viewports, wait for `RenderQueue::wait_handled`, then drop the `HostedWindow` on the window's
thread. Dropping it while a host is held leaks the window and logs an error. Pass a clone for cheaply cloned window
types such as SDL's. It supports Win32 and AppKit windows, the latter made on the main thread.

`OffscreenWindowHost::new(width, height)` is a window shown on no screen, on every platform. Its viewports are laid out,
drawn and captured like any other, with no display or native window. `set_size` resizes it from the next frame. At
zero size it draws no frame, for a host that only captures.

## Libraries

`RendererLibraries::new(layout)` finds DXC and the DLSS runtimes flat in the install's `bin/`
([xrf-directories](../xrf-directories/README.md)) and nowhere else; a development build stages them into
`target/<profile>/bin/`. The renderer's pictures and tables are compiled into it.

## Shader overrides

`ShaderOverrides::read(&search, names)` reads the renderer's shader sources a game tree holds under `shaders\xrf`,
through the tree as any game file is read, archives included. Each file mirrors the path of a module the caller names
(`EmbeddedShaders::list_names`). The result goes to the renderer as `RenderCommand::ShaderOverrides`. Files the same as
their embedded module, as the shipped sources are, are not counted as overrides, and a file named after no module is
ignored.

## Textures

`TextureResolver::new(roots, scope, known)` resolves and reads a render source's texture references within its roots and
texture scope. References are resolved up front (`ResolvedTexture`, as a level does at open) or on first request.
`read`, `read_sequence` and `get_stamp` take the [xrf-vfs](../xrf-vfs/README.md) host to search; `forget` makes the next
read resolve a file again, and `extend` adds references resolved elsewhere, such as a level's spawned models.

A texture's cache key is its texture scope (`get_texture_scope`). A texture found in the shared tree, or not found,
takes the roots' key alone (`get_shared_key`), so levels over one tree load it once. A texture beside the level takes a
key of the level's own.

## Renderer cache

Every host hands the renderer the [xrf-cache](../xrf-cache/README.md) `AppCacheStore` named `RENDERER_CACHE_CLIENT`
(`renderer`) as its `DerivedDataCache`. It keeps the driver's compiled pipelines and the terrain heights the renderer
integrates from bump maps.

## Process activity

`ProcessActivity::hold(reason)` keeps the process at full speed while held, for unwatched work whose results are
awaited, such as a game driven in a hidden window. On macOS it holds a user-initiated, latency-critical process
activity, so App Nap does not throttle timers and CPU. On other platforms it does nothing.

## Checks

Run `cargo test --locked -p xrf-renderer-host` from the repository root.
