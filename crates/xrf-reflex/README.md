# xrf-reflex

NVIDIA Reflex Low Latency for the renderer's D3D12 device, through the NVAPI that NVIDIA's driver installs.

[xrf-renderer](../xrf-renderer/README.md) uses it while a low-latency window draws and the setting is on. The renderer's
own pacer applies any frame rate limit first, then the driver's sleep starts the frame just in time for the GPU.

## Usage

`Reflex::start` loads the driver's `nvapi64.dll` and resolves the functions it needs; nothing of NVAPI is linked or
shipped. On another platform, Vulkan, a non-NVIDIA GPU or an old driver it returns the reason as an error, and the
renderer keeps its own pacing.

Make every call on the render thread:

- `set_sleep_mode(ReflexSleepMode)` sets Low Latency and Boost. Call it only when the mode changes. The driver's own
  frame rate limit stays off.
- `sleep()` waits for the driver's moment to start the frame. Call it once at the start of each frame.
- `set_marker(frame, ReflexMarker)` reports the frame's simulation, input sample, render submit and present. Frame
  numbers must strictly increase.
- `get_latency()` returns the mean time from simulation start to the GPU finishing the frame, over recent frames.

## The `sdk` feature

The bindings in `src/nvapi` are written by hand from NVAPI's headers (MIT, `LICENSE-nvapi-MIT`), pinned by commit in
`cli/sdks/fetch.mjs` and fetched to `.sdks/nvapi` (`NVAPI_SDK`).

On Windows with `sdk`, the build script compiles a probe of those headers (`src/nvapi/nvapi_layout.c`), and the tests
compare each struct's size, field offsets and version word, the marker numbers and the interface IDs with it. Without
the feature the tests check the same numbers against literals.

## Checks

Run `cargo test --locked -p xrf-reflex --features sdk` after `cargo make fetch-sdks`.
