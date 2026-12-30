use xrf_error::XrfResult;
use xrf_renderer_core::RayQueryDevice;

use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_trace_device::RayTraceDevice;
use crate::ray::ray_tracing::RayTracing;

/// Started device of one compiler: a GPU holding its ray scene behind its own tracer `T`, or the CPU.
pub(crate) struct RayDevice<T> {
  gpu: Option<T>,
  traced_on: RayTraceDevice,
}

impl<T> RayDevice<T> {
  /// Starts the device of `tracing`, passing the GPU's ray scene to `start` to create the tracer.
  ///
  /// `Auto` falls back to the CPU when no GPU starts, the GPU refuses the scene or `start` fails. The log names the
  /// device, with `what` as the rays traced, and warns of a fallback.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend when no GPU traces rays, the GPU refuses the ray scene, or `start` fails.
  pub(crate) fn start(
    tracing: &RayTracing,
    scene: RayScene<'_>,
    what: &str,
    start: impl FnOnce(RayGpuScene) -> XrfResult<T>,
  ) -> XrfResult<Self> {
    let device: Self = match tracing.get_backend() {
      RayBackend::Cpu => Self::on_cpu(None),
      RayBackend::Gpu => Self::on_gpu(tracing, scene, start)?,
      RayBackend::Auto => Self::or_cpu(Self::on_gpu(tracing, scene, start)),
    };

    match device.traced_on.get_fallback() {
      Some(reason) => log::warn!("Tracing {what} on the CPU, as no GPU could: {reason}"),
      None => log::info!("Tracing {what} on {}", device.traced_on),
    }

    Ok(device)
  }

  fn on_gpu(
    tracing: &RayTracing,
    scene: RayScene<'_>,
    start: impl FnOnce(RayGpuScene) -> XrfResult<T>,
  ) -> XrfResult<Self> {
    let device: &RayQueryDevice = tracing.start_gpu()?;

    Ok(Self {
      gpu: Some(start(RayGpuScene::new(device, scene.tracer, scene.shadows)?)?),
      traced_on: RayTraceDevice::Gpu {
        name: device.name.clone(),
      },
    })
  }

  /// Returns the started GPU, or the CPU with the reason the GPU did not start.
  pub(crate) fn or_cpu(started: XrfResult<Self>) -> Self {
    started.unwrap_or_else(|error| Self::on_cpu(Some(error.to_string())))
  }

  fn on_cpu(fallback: Option<String>) -> Self {
    Self {
      gpu: None,
      traced_on: RayTraceDevice::Cpu { fallback },
    }
  }

  /// Returns the tracing device, for reports.
  pub(crate) fn get_traced_on(&self) -> &RayTraceDevice {
    &self.traced_on
  }

  /// Returns the GPU's tracer, or `None` on the CPU.
  pub(crate) fn get_gpu(&self) -> Option<&T> {
    self.gpu.as_ref()
  }
}
