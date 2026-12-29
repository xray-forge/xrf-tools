# xrf-reflex

NVIDIA Reflex Low Latency for the renderer's device: on D3D12 through the NVAPI that NVIDIA's driver installs, on Vulkan
through the driver's `VK_NV_low_latency2`.

[xrf-renderer](../xrf-renderer/README.md) uses it while a low-latency window draws and the setting is on. The renderer's
own pacer applies any frame rate limit first, then the driver's sleep starts the frame just in time for the GPU.

## Usage

`Reflex::start` finds the device's API. On D3D12 it loads the driver's `nvapi64.dll` and resolves the functions it needs;
nothing of NVAPI is linked or shipped. On another API, a non-NVIDIA GPU or an old driver it returns the reason as an
error, and the renderer paces the frames itself.

Vulkan asks for more before it paces anything:

- Open the device with every one of `Reflex::list_vulkan_extensions()`, as `VulkanDevices::open` of
  [xrf-renderer-core](../xrf-renderer-core/README.md) does.
- Configure each surface with `Reflex::configure` in place of `wgpu::Surface::configure`, since its swapchain must be
  created for low latency. On other APIs the two are the same.

Vulkan paces each swapchain apart, so the calls below take the low-latency window's surface; D3D12 ignores it. A surface
without a Vulkan swapchain of its own is not paced.

Make every call on the render thread:

- `set_sleep_mode(surface, ReflexSleepMode)` sets Low Latency and Boost. Call it only when the mode changes or the
  surface was configured again. The driver's own frame rate limit stays off.
- `sleep(surface)` waits for the driver's moment to start the frame. Call it once at the start of each frame.
- `set_marker(surface, frame, ReflexMarker)` reports the frame's simulation, input sample, render submit and present.
  Frame numbers must strictly increase. Mark the present only of a frame that presents: on Vulkan a sleep needs one
  since the last sleep, and is skipped without.
- `get_latency(surface)` returns the mean time from simulation start to the GPU finishing the frame, over recent frames.

## The `sdk` feature

The bindings in `src/nvapi` are written by hand from NVAPI's headers (MIT, `LICENSE-nvapi-MIT`), pinned by commit in
`cli/sdks/fetch.mjs` and fetched to `.sdks/nvapi` (`NVAPI_SDK`).

On Windows with `sdk`, the build script compiles a probe of those headers (`src/nvapi/nvapi_layout.c`), and the tests
compare each struct's size, field offsets and version word, the marker numbers and the interface IDs with it. Without
the feature the tests check the same numbers against literals.

## Checks

Run `cargo test --locked -p xrf-reflex --features sdk` after `cargo make fetch-sdks`.
