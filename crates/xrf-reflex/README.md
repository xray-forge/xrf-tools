# xrf-reflex

NVIDIA Reflex Low Latency for the renderer's D3D12 device, through the NVAPI NVIDIA's driver installs.

[xrf-renderer](../xrf-renderer/README.md) is its one user: while a low-latency window draws and the setting asks for
it, the driver's sleep starts each frame just in time for the GPU, after the renderer's own pacer has held any frame
rate limit.

## Running

Nothing of NVAPI is linked or shipped. `Reflex::start` loads the driver's `nvapi64.dll`, resolves the functions it
calls through `nvapi_QueryInterface` and starts NVAPI; it answers why it cannot instead (Vulkan, no NVIDIA driver, a
driver without a function, a failed start), never panicking. The calls, all on the render thread:

- `set_sleep_mode(ReflexSleepMode)`: Low Latency and Boost, on a change only. The driver's own frame rate limit is left
  off: the renderer's pacer keeps the limit.
- `sleep()`: once at each frame's very start, where the driver waits for the frame's moment.
- `set_marker(frame, ReflexMarker)`: the frame's simulation, input sample, render submit and present, its id strictly
  increasing over the run.
- `get_latency()`: the driver's report of the recent frames, `ReflexLatencyReport::game_to_render_latency` the mean
  from simulation start to the GPU finishing the frame.

A non-NVIDIA GPU, Vulkan, or another platform answers an error from `start`, and the renderer keeps its own pacing.

## The `sdk` feature

The bindings in `src/nvapi` are written against NVAPI's headers, pinned by commit in `cli/sdks/fetch.mjs` and placed
under `.sdks/nvapi` (`NVAPI_SDK`). With `sdk`, the build script compiles a probe of those headers
(`src/nvapi/nvapi_layout.c`), and the tests compare each struct's size, field offsets and version word, the marker
numbers and the interface ids with it. Without it the tests still pin the same numbers as literals.

The bindings derive from NVAPI's headers (MIT, `LICENSE-nvapi-MIT`).

## Checks

Run `cargo test --locked -p xrf-reflex --features sdk` after `cargo make fetch-sdks`.
