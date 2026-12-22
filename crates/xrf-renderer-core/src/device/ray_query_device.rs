#![expect(
  unsafe_code,
  reason = "opts into wgpu's experimental ray queries, which wgpu marks unsafe"
)]

use std::path::Path;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};

use crate::device::gpu_adapters::GpuAdapters;
use crate::device::gpu_instances::GpuInstances;
use crate::device::ray_query_device_descriptor::RayQueryDeviceDescriptor;
use crate::device::render_gpu::RenderGpu;

/// A GPU device without a window that traces rays in compute shaders (`EXPERIMENTAL_RAY_QUERY`), for tools tracing
/// offline rather than drawing.
///
/// D3D12 compiles ray query shaders only through DXC, so it is tried only where a DXC library is given; Vulkan needs
/// none and is tried after it, or alone. Apple platforms trace on Metal alone, as the renderer draws there. A clone is
/// the same device, for what traces beside it.
#[derive(Clone, Debug)]
pub struct RayQueryDevice {
  pub device: wgpu::Device,
  pub queue: wgpu::Queue,
  /// The adapter's name and backend, as a report names the GPU that traced: `NVIDIA GeForce RTX 5080 (D3D12)`.
  pub name: String,
}

impl RayQueryDevice {
  pub const FEATURES: wgpu::Features = wgpu::Features::EXPERIMENTAL_RAY_QUERY;

  /// Starts a device as `descriptor` asks: on Metal on Apple platforms; elsewhere on D3D12 where it names DXC and the
  /// adapter traces there, else on Vulkan; on the GPU it names where that GPU traces rays, else the high-performance
  /// one.
  ///
  /// The adapter's own limits are asked for, so a tool can bind buffers as large as the device allows.
  ///
  /// # Errors
  ///
  /// Returns an error naming why each backend tried could not trace rays.
  pub fn request(descriptor: RayQueryDeviceDescriptor<'_>) -> XrfResult<Self> {
    if cfg!(target_vendor = "apple") {
      return Self::request_on(wgpu::Backends::METAL, None, descriptor);
    }

    let d3d12: Option<XrfResult<Self>> = descriptor
      .dxc
      .map(|dxc| Self::request_on(wgpu::Backends::DX12, Some(dxc), descriptor));

    match d3d12 {
      Some(Ok(device)) => Ok(device),
      Some(Err(d3d12)) => Self::request_on(wgpu::Backends::VULKAN, None, descriptor)
        .map_err(|vulkan| XrfError::internal(format!("{d3d12}; {vulkan}"))),
      None => Self::request_on(wgpu::Backends::VULKAN, None, descriptor),
    }
  }

  /// The adapter `gpu` names on `instance` where it traces rays; else, with a warning where one was named, the
  /// high-performance one.
  fn request_adapter(
    instance: &wgpu::Instance,
    backends: wgpu::Backends,
    label: &str,
    gpu: Option<RenderGpu>,
  ) -> XrfResult<wgpu::Adapter> {
    if let Some(gpu) = gpu {
      match GpuAdapters::find(instance, backends, gpu, |adapter| {
        adapter.features().contains(Self::FEATURES)
      }) {
        Some(adapter) => return Ok(adapter),
        None => log::warn!("The chosen GPU ({gpu}) does not trace rays on {label}; tracing on the automatic one"),
      }
    }

    GpuAdapters::request_automatic(instance, false)
      .map_err(|error| XrfError::internal(format!("No {label} GPU to trace rays on: {error}")))
  }

  /// Starts a device on `backends`, compiling with `dxc` where given, as `asked` names its GPU and instance flags.
  fn request_on(backends: wgpu::Backends, dxc: Option<&Path>, asked: RayQueryDeviceDescriptor<'_>) -> XrfResult<Self> {
    let label: &str = if backends == wgpu::Backends::DX12 {
      "D3D12"
    } else if backends == wgpu::Backends::METAL {
      "Metal"
    } else {
      "Vulkan"
    };
    let mut descriptor: wgpu::InstanceDescriptor = wgpu::InstanceDescriptor::new_without_display_handle();

    descriptor.backends = backends;
    descriptor.flags = asked.flags;

    if let Some(dxc) = dxc {
      descriptor.backend_options.dx12.shader_compiler = wgpu::Dx12Compiler::DynamicDxc {
        dxc_path: dxc.to_string_lossy().into_owned(),
      };
    }

    let instance: wgpu::Instance = GpuInstances::create(|| wgpu::Instance::new(descriptor));
    let adapter: wgpu::Adapter = Self::request_adapter(&instance, backends, label, asked.gpu)?;
    let name: String = format!("{} ({label})", adapter.get_info().name);

    if !adapter.features().contains(Self::FEATURES) {
      return Err(XrfError::unsupported(format!(
        "The GPU '{name}' cannot trace rays in a shader"
      )));
    }

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
      label: Some("xrf ray queries"),
      required_features: Self::FEATURES,
      required_limits: adapter.limits(),
      // SAFETY: only ray queries are asked for of the experimental features, and only where the adapter has them;
      // wgpu's own validation stands between them and the driver as for any other feature.
      experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
      ..Default::default()
    }))
    .map_err(|error| XrfError::internal(format!("The GPU '{name}' did not start: {error}")))?;

    // Without a handler wgpu ends the process on an error no scope catches, running out of memory among them.
    device.on_uncaptured_error(Arc::new(|error: wgpu::Error| {
      log::error!("GPU error: {error}");
    }));

    Ok(Self { device, queue, name })
  }
}
