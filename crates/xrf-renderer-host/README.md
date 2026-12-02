# xrf-renderer-host

Host-side pieces for [xrf-renderer](../xrf-renderer/README.md): window hosts for viewports, the renderer's file
resources, texture resolution, and the on-disk pipeline cache. It has no application shell, so the desktop app and other
native hosts build their renderer from the same pieces.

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
- Only Windows is verified; the macOS host compiles but is not run.

Hosts that own their window can use `HostedWindow::new(window)` instead, which wraps any window with a
`raw-window-handle` handle and keeps it alive while any host is held. `get_host` returns the host for its viewports.
To close it, detach its viewports, wait for `RenderQueue::wait_handled`, then drop the `HostedWindow` on the window's
thread. Dropping it while a host is held leaks the window and logs an error. Pass a clone for cheaply cloned window
types such as SDL's. It supports Win32 windows only.

## Resources

`PackagedRenderResources::locate(resource_dir)` reads the renderer resources from `resources/renderer` in a packaged
application, or from the renderer checkout (`RENDER_RESOURCES_SOURCE`) in development builds, and logs which it used.

## Textures

`TextureResolver::new(roots, scope, known)` resolves and reads a render source's texture references within its roots
and texture scope. References are resolved up front (`ResolvedTexture`, as a level does at open) or on first request.
`read`, `read_sequence` and `get_stamp` take the [xrf-vfs](../xrf-vfs/README.md) host to search; `forget` makes the
next read resolve a file again.

## Pipeline cache

`DiskCacheStore::new(&cache)` stores the driver's compiled pipelines as the renderer's `RenderCacheStore`, in the
`DiskCacheStore::CLIENT` (`renderer`) folder of an [xrf-cache](../xrf-cache/README.md) `AppCache`. All hosts use the
same folder.

## Checks

Run `cargo test --locked -p xrf-renderer-host` from the repository root.
