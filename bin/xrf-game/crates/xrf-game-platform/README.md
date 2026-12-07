# xrf-game-platform

The game's window and input over [SDL 3](https://libsdl.org/). It is the only crate that names SDL: the rest of the
game reads `PlatformEvent`s and controls the window with `PlatformWindowCommand`s.

## Start

`Platform::start()` loads SDL, starts its video and gamepad subsystems, and must run on the main thread, which SDL
claims. `open_window(&PlatformWindowRequest)` opens a resizable, centred window, windowed or fullscreen. Both stay on
that thread.

On Windows every binary delay-loads `SDL3.dll` (`.cargo/config.toml`), so binaries that never start the platform run
without it. `start` loads it by full path from the install's `bin/`, where packaged games ship it and the game's
build script stages the `cargo make fetch-sdks` copy for a development build. The build script adds `SDL3_LIB_DIR` to
the linker path for `SDL3.lib`. SDL is fetched only for Windows, so the Linux CI job skips the `xrf-game` crates.

## Events

`Platform::wait(timeout, &mut events)` waits until an event arrives or the timeout passes, then appends every waiting
event; a zero timeout only polls. The main thread thus sleeps until input or its own next work. SDL waits whole
milliseconds and returns one short, so the platform asks for one more: waits end up to about a millisecond late, never
early (asked 4 ms, 4.4 ms median and 5.5 ms at p99 on Windows).

Other threads end the wait with a `PlatformWaker`, which pushes a user event that appends nothing.

- It can be created before the platform starts; `Platform::attach` takes it, and earlier wakes end the first wait.
- Wakes while a wake event is queued count as that one. The waker is settled as each such event is taken, so no wake
  is lost.
- `to_waker` returns a standard `Waker` for crates that know nothing of the platform.

Each event carries its SDL clock time (`PlatformEvent::at`):

| Kind                        | Carries                                                                            |
| --------------------------- | ---------------------------------------------------------------------------------- |
| `Quit`                      | Close button or system quit request                                                |
| `Resized`                   | New drawable size in device pixels                                                 |
| `Shown`, `Focused`          | Minimised or shown again; focus gained or lost                                     |
| `Key`                       | Physical key as a `PlatformScancode` (SDL and USB HID numbers), down state, repeat |
| `Text`                      | Typed text while text input is on                                                  |
| `MouseMoved`, `MouseButton` | Position in logical units (`None` for agent motion without a position), motion     |
| `MouseWheel`                | Notches, up and right positive, flipped wheels corrected                           |
| `Gamepad*`                  | Pad connected or removed, buttons and axes by SDL numbers, axes from -1 to 1       |

Gamepads are opened on connect, which makes SDL report their buttons. Events the game ignores are dropped.

## Window

- `PlatformWindow::create_hosted()` returns the window for renderer viewports: an `xrf-renderer-host` `HostedWindow`
  over an SDL window clone. Drop it on the main thread after its viewports' detach is handled.
- `get_size()` returns the drawable size in device pixels, and `get_scale()` the display scale.
- `apply(PlatformWindowCommand)` sets the mode or windowed size, grabs the cursor (hidden, confined, raw motion), and
  toggles text input.
- `get_clipboard_mut()` returns the system clipboard as text (`PlatformClipboard`) on the main thread. `read` returns
  its text, or `None` when empty or unreadable; `write` drops NULs, which SDL text cannot carry and the `sdl3` crate
  panics on. Read and write failures are each logged once until the clipboard works again. Access goes through
  `PlatformClipboardAccess`, so tests use a double without SDL.

`Platform::show_error(title, message)` shows a modal system error dialog and waits until it is closed. It loads SDL but
needs neither a started platform nor a window, so it works after the window is gone, as a crash report needs it.

Windows does not give foreground focus to a window started from a background process, such as an agent bridge, so it
has no keyboard focus until clicked.

## Checks

Run `cargo test --locked -p xrf-game-platform` from the repository root. Tests convert SDL events without calling the
library; opening a window is checked by running the game.
