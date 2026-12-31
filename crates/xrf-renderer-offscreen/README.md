# xrf-renderer-offscreen

Runs [xrf-renderer](../xrf-renderer/README.md) over a [world](../xrf-world/README.md) with no window, for a program that
only captures pictures, such as a command. It needs a GPU but no display.

`OffscreenRenderer::new` prepares a renderer with the default settings, but without vsync, as no display is waited for.
Settings sent to the queue later replace all of these, so keep vsync off in them. The renderer's thread starts with the
first viewport. What to draw is the caller's:

1. Call `override_shaders` with the game tree's search, as the game and the editor do.
2. Attach a viewport to `get_queue` and `get_world`, with an `OffscreenWindowHost` of
   [xrf-renderer-host](../xrf-renderer-host/README.md). `IconRenderer::attach` of
   [xrf-icon-renderer](../xrf-icon-renderer/README.md) does this for icons.
3. Show a source in the world and send a capture to the queue.

Dropping the renderer detaches every viewport, stops the thread and waits up to five seconds for the GPU to be released.
Drop what draws through it first, as nothing answers a capture afterwards.

A program that already runs a renderer attaches to that one instead.

## Checks

Run `cargo test --locked -p xrf-icon-renderer`: its drawing test runs through this crate, on macOS only, and is skipped
without a GPU.
