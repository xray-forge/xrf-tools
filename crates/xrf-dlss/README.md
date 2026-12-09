# xrf-dlss

NVIDIA DLSS super resolution and ray reconstruction for the renderer's views, through NGX on wgpu's Vulkan and D3D12
backends.

[xrf-renderer](../xrf-renderer/README.md) is its one user: it starts its devices through this crate and resolves a view
with an upscaler or a ray reconstructor in place of its own upscaling.

## The `sdk` feature

A build has DLSS when `sdk` is on and the target is x86-64 Windows or Linux, the targets NGX's static library ships for.
Other builds keep the same types without DLSS, so code using them compiles, and binaries enabling the feature build,
for every target:

- `DlssInstance` starts plain devices.
- `request_device` always answers a `DlssTask` with no DLSS.
- `Dlss`, `DlssUpscaler` and `DlssRayReconstructor` cannot be made.
- `Dlss::IS_BUILT` says which build this is.

The renderer's `dlss` feature, and through it the editor's and the game's, turns `sdk` on.

Building with DLSS needs NVIDIA's DLSS SDK (`DLSS_SDK`), the Vulkan headers (`VULKAN_SDK`) and libclang
(`LIBCLANG_PATH`). `cargo make fetch-sdks` places them under `.sdks/`, where `.cargo/config.toml` points those
variables, as [DEVELOPMENT.md](../../DEVELOPMENT.md) describes.

The build script binds NGX's C API with bindgen, compiles its inline helpers, links the static library, records the
SDK runtime library's location, and sets the `xrf_dlss_sdk` cfg that gates the crate's code. Adding a target means
updating that script's table, the manifest's `ash` dependency, and what `cli/sdks/fetch.mjs` fetches.

The NGX glue is derived from dlss_wgpu (MIT OR Apache-2.0, `LICENSE-dlss_wgpu-MIT` and `LICENSE-dlss_wgpu-APACHE`).

## Start DLSS on a device

DLSS must be requested before the device exists, so the renderer makes its wgpu instance through `DlssInstance`.

```rust,ignore
let instance = DlssInstance::new(descriptor, true, Some(runtime_directory));
let adapter = pollster::block_on(instance.instance.request_adapter(&options))?;
let (device, queue, dlss) = instance.request_device(&adapter, &device_descriptor)?;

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

**`DlssInstance::new(descriptor, is_upscaled, runtime)`** makes the instance; `instance` is the plain `wgpu::Instance`.

With `is_upscaled`:

- with Vulkan as the only backend, it adds the instance extensions NGX needs;
- with D3D12 as the only backend (Windows only), it prepares NGX for the device.

Otherwise it gives a plain instance, as it does, with a warning, where NGX's Vulkan extensions fail.

`runtime` is the directory the application ships NGX's runtime library in (`Dlss::RUNTIME_LIBRARY`, `nvngx_dlss.dll` on
Windows, with ray reconstruction's beside it). NGX also searches the SDK the build used.

**`request_device(adapter, descriptor)`** answers the device, its queue and a `DlssTask`.

- On Vulkan it adds NGX's device extensions where the adapter has them; on D3D12 it starts NGX only on an NVIDIA
  adapter.
- NGX takes about a second to start, so it starts on its own thread (`xrf-dlss`) and the device is answered at once.
- `DlssTask::get` waits for the rest of the start and answers `Option<Dlss>`: `None`, logged, for a GPU or driver
  without DLSS. Dropping the task also waits for the start.
- Only wgpu failing to create the device is an error.

`DlssTask::release_dropped`, called each frame, releases the upscalers and reconstructors views dropped, once the GPU
has finished with them.

`Dlss` is cheap to clone and shares NGX between a device's views. `has_ray_reconstruction` says whether the GPU and
driver also support ray reconstruction.

## Upscale a view

Each view makes its own feature:

- `create_upscaler(DlssUpscalerSettings)` makes a `DlssUpscaler` for super resolution. With `is_hdr`, the
  colour is linear light and NGX applies exposure itself.
- `create_ray_reconstructor(DlssRaySettings)` makes a `DlssRayReconstructor`, which denoises and upscales.
  Its colour must be linear light already exposed: ray reconstruction applies no exposure.

| `DlssQuality`      | Render size per side |
| ------------------ | -------------------- |
| `Native` (DLAA)    | 100%                 |
| `Quality`          | about 2/3            |
| `Balanced`         | about 58%            |
| `Performance`      | 1/2                  |
| `UltraPerformance` | 1/3                  |

The preset is a `DlssPreset` or `DlssRayPreset`. `Default` is NVIDIA's pick, which a driver update may change.

Both feature types answer:

- `get_render_range`: the render sizes they accept, a `DlssRenderRange`.
- `is_fitting`: whether they still match a view's settings, or a new one is needed.
- `record(encoder, inputs)`, each frame: writes the inputs' barriers into `encoder` and answers a command buffer of
  NGX's work. Submit it right after `encoder`'s commands and before anything recorded later.

### Inputs

`DlssInputs` and `DlssRayInputs` hold texture views at the render size:

- the colour;
- a reversed depth (one at the near plane);
- each pixel's motion back to where it was the frame before, with `motion_scale` converting it to render pixels;
- the sample jitter in render pixels, and the render size;
- the output: a storage texture at the output size;
- `is_reset`, which forgets the history on the first frame or after a cut.

Ray reconstruction also takes:

- diffuse and specular albedo;
- normals, with roughness in the fourth channel;
- hit distances of reflection and indirect rays, in metres;
- the unjittered view and projection;
- optionally, the frame before and after its transparent layers.

Neither feature takes a current-colour bias mask (`pInBiasCurrentColorMask`). It serves super resolution's preset F
alone; the transformer presets ignore it (DLSS Programming Guide, "Biasing the Current Frame"); and ray
reconstruction's models E and F drew rain-rippled water the same with a 0.8 mask and without.

NGX's own messages are logged under the `xrf_dlss::ngx` target while its debug level is on when NGX starts. The
default filter holds it at warn, so NGX starts silent unless `RUST_LOG` lets it through, such as `xrf_dlss::ngx=debug`.

## Checks

Run `cargo test --locked -p xrf-dlss`; add `--features sdk` to build the NGX glue.

Sources: the [instance](src/dlss_instance.rs), [the start's task](src/dlss_task.rs), [`Dlss`](src/dlss.rs), the
[upscaler](src/upscaler/dlss_upscaler.rs), the [ray reconstructor](src/reconstruction/dlss_ray_reconstructor.rs), and
the [build script](build.rs). The NGX glue under `src/ngx` is split into starting NGX on a device (`sdk`), the features
it makes (`feature`), and the graphics APIs it runs on (`backend`).
