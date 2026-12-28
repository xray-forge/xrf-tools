# xrf-game-platform

The game's window and input, over [SDL 3](https://libsdl.org/). It is the only crate that names SDL: the rest of the
game reads `PlatformEvent`s and controls the window with `PlatformWindowCommand`s.

## Starting

`Platform::start(display)` loads SDL and starts its video and gamepad subsystems on the desktop. With
`PlatformDisplay::Offscreen` it uses the SDL `dummy` video driver, which needs no display and shows no window. It must
run on the main thread, which SDL claims. `open_window(&PlatformWindowRequest)` opens a resizable, centred window,
windowed or fullscreen, on the same thread.

On Windows, every binary delay-loads `SDL3.dll` (configured in `.cargo/config.toml`), so binaries that never start the
platform run without it. `start` loads the DLL by full path from the install's `bin/` directory. Packaged games ship it
there, and for development builds the game's build script copies the one `cargo make fetch-sdks` downloads. SDL is only
fetched for Windows, so the Linux CI job skips the `xrf-game` crates.

## Events

`Platform::wait(timeout, &mut events)` waits until an event arrives or the timeout passes, then appends every waiting
event. A zero timeout only polls. The main thread therefore sleeps until there is input or work of its own. SDL waits in
whole milliseconds and can return early, so the platform asks for one more: waits end up to about 1 ms late, never early
(a 4 ms wait takes 4.4 ms at the median and 5.5 ms at p99 on Windows).

Other threads end a wait with a `PlatformWaker`:

- it can be created before the platform starts and attached with `Platform::attach`; earlier wakes end the first wait;
- several wakes while one is queued count as one, and no wake is lost;
- `to_waker` returns a standard `Waker` for crates without a platform dependency.

Each event carries its SDL timestamp (`PlatformEvent::at`):

| Event                       | Carries                                                                           |
| --------------------------- | --------------------------------------------------------------------------------- |
| `Quit`                      | The close button or a system quit request.                                        |
| `Resized`                   | The new drawable size in device pixels.                                           |
| `Shown`, `Focused`          | Minimised or shown again; focus gained or lost.                                   |
| `Key`                       | The physical key as a `PlatformScancode` (SDL and USB HID numbers), down, repeat. |
| `Text`                      | Typed text, while text input is on.                                               |
| `MouseMoved`, `MouseButton` | Position in logical units (`None` for scripted motion without one) and motion.    |
| `MouseWheel`                | Notches, up and right positive, with flipped wheels corrected.                    |
| `Gamepad*`                  | Pad connected or removed, buttons and axes by SDL number, axes from -1 to 1.      |

Gamepads are opened when connected. Events the game does not use are dropped.

## Window

- `PlatformWindow::create_host()` returns the host renderer viewports draw into (`PlatformWindowHost`): the window, as
  an `xrf-renderer-host` `HostedWindow`, or an `OffscreenWindowHost` of its size when the platform is offscreen. Drop it
  on the main thread after its viewports are detached.
- `get_size()` returns the drawable size in device pixels; `get_scale()` returns the display scale.
- `apply(PlatformWindowCommand)` shows or hides the window, sets its mode or size, grabs the cursor (hidden,
  confined, raw motion), or toggles text input.
- `get_clipboard_mut()` returns the system clipboard as text. `read` returns `None` when it is empty or unreadable;
  `write` drops NUL characters, which SDL cannot carry. Failures are logged once until the clipboard works again. Tests
  use a double through `PlatformClipboardAccess`.

`Platform::show_error(title, message)` shows a modal system error dialog and waits for it to close. It needs neither a
started platform nor a window, so crash reports can use it after the window is gone.

`PlatformProcess::terminate(code)` ends the process at once, with no destructor or exit handler, for a shutdown whose
threads are stuck.

Windows does not give keyboard focus to a window started from a background process, such as an agent bridge, until it is
clicked.

## Checks

Run `cargo test --locked -p xrf-game-platform` from the repository root. Tests convert SDL events without calling the
library; opening a window is checked by running the game.
