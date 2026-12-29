# xrf-dlss

NVIDIA DLSS super resolution and ray reconstruction for the renderer's views, through NGX on wgpu's Vulkan and D3D12
backends. [xrf-renderer](../xrf-renderer/README.md) starts it on its devices and resolves a view with an
upscaler or a ray reconstructor instead of its own upscaling.

## The `sdk` feature

A build includes DLSS when `sdk` is on and the target is x86-64 Windows or Linux, the targets NGX's static library ships
for. Every other build has the same types without DLSS, so code using them still compiles: `DlssInstance` makes a plain
instance, and `DlssTask::get` always returns `None`. `Dlss::IS_BUILT` says which build it is. The renderer's `dlss`
feature, which the editor and the game enable, turns `sdk` on.

Building with it needs NVIDIA's DLSS SDK (`DLSS_SDK`), the Vulkan headers (`VULKAN_SDK`) and libclang (`LIBCLANG_PATH`).
`cargo make fetch-sdks` puts them under `.sdks/`, where `.cargo/config.toml` points those variables, as
[DEVELOPMENT.md](../../DEVELOPMENT.md) describes.

The build script generates bindings of NGX's C API, compiles its inline helpers, links the static library and sets the
`xrf_dlss_sdk` cfg. A new target needs an entry in that script's table, in the manifest's `ash` dependency and in
`cli/sdks/fetch.mjs`.

The NGX glue is derived from dlss_wgpu (MIT OR Apache-2.0, `LICENSE-dlss_wgpu-MIT` and `LICENSE-dlss_wgpu-APACHE`).

## Start DLSS on a device

NGX needs its Vulkan extensions before the instance and the device exist, so the wgpu instance is created through
`DlssInstance`, and a Vulkan device is opened with those it lists, by `VulkanDevices` of
[xrf-renderer-core](../xrf-renderer-core/README.md):

```rust,ignore
let instance = DlssInstance::new(descriptor, true, Some(runtime_directory));
let adapter = pollster::block_on(instance.instance.request_adapter(&options))?;
let extensions = instance.list_device_extensions(&adapter);
let (device, queue) = VulkanDevices::open(&adapter, &device_descriptor, &[&extensions])?;
let dlss = instance.start(&adapter, &device, &queue);

// Other start-up work here runs while NGX starts.
if let Some(dlss) = dlss.get() {
  let upscaler = dlss.create_upscaler(DlssUpscalerSettings {
    output: (1920, 1080),
    quality: DlssQuality::Quality,
    preset: DlssPreset::Default,
    is_hdr: true,
  })?;
  let ngx: wgpu::CommandBuffer = upscaler.record(&mut encoder, &inputs)?;

  queue.submit([encoder.finish(), ngx]);
}
```

- `DlssInstance::new` prepares for DLSS only when asked to and when the descriptor's one backend is Vulkan or, on
  Windows, D3D12. Its last argument is the directory the application ships NGX's runtime libraries in:
  `Dlss::RUNTIME_LIBRARY` and ray reconstruction's beside it. NGX searches nowhere else, not even the SDK's directory.
- `start` returns at once with a `DlssTask`, because NGX takes about a second to start on its own thread. It starts
  nothing on a Vulkan device opened without the extensions. A D3D12 device needs none and is opened as any other.
- `DlssTask::get` waits for the start and returns `None`, with a log line, when the GPU or driver has no DLSS. Dropping
  the task waits too.
- `DlssTask::release_dropped`, called every frame, releases the features that views dropped once the GPU has finished
  with them.
- `Dlss` is cheap to clone and shared by a device's views. `has_ray_reconstruction` says whether the GPU and driver
  support that as well.

The first start in a process also asks the driver to fetch newer DLSS libraries.

## Upscale a view

Each view creates its own feature:

- `create_upscaler` returns a `DlssUpscaler` for super resolution. With `is_hdr` its colour is linear light, which NGX
  exposes itself.
- `create_ray_reconstructor` returns a `DlssRayReconstructor`, which denoises and upscales. Its colour must be linear
  light already exposed.

| `DlssQuality`      | Render size per side |
| ------------------ | -------------------- |
| `Native` (DLAA)    | 100%                 |
| `Quality`          | about 2/3            |
| `Balanced`         | about 58%            |
| `Performance`      | 1/2                  |
| `UltraPerformance` | 1/3                  |

`DlssPreset` and `DlssRayPreset` choose NGX's model. `Default` is NVIDIA's choice, which a driver update may change.

Both features have the same methods:

- `get_render_range` returns the render sizes they accept.
- `is_fitting` returns whether they still match a view's settings; otherwise the view needs a new one.
- `record(encoder, inputs)` writes the inputs' barriers into `encoder` and returns a command buffer of NGX's work.
  Submit it right after `encoder`'s commands and before anything recorded later.

`DlssInputs` and `DlssRayInputs` describe each input. Depth is reversed (one at the near plane), motion points back to
the previous frame, and the output is a storage texture. Set `is_reset` on the first frame or after a cut. Ray
reconstruction also takes albedo, normals with roughness, the rays' hit distances and the unjittered matrices.

There is no input for a current-colour bias mask (`pInBiasCurrentColorMask`): only super resolution's preset F uses one,
and ray reconstruction's models E and F drew rain-rippled water the same with and without it.

NGX's own messages are logged under the `xrf_dlss::ngx` target, only when that target's debug level is on as NGX starts,
for example with `RUST_LOG=xrf_dlss::ngx=debug`.

## Checks

Run `cargo test --locked -p xrf-dlss`; add `--features sdk` to build the NGX glue.
