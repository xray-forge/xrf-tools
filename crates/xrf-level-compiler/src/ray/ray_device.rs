use xrf_error::XrfResult;
use xrf_renderer_core::RayQueryDevice;

use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_trace_device::RayTraceDevice;
use crate::ray::ray_tracing::RayTracing;

/// What traces a compiler's rays once started: a GPU holding the compiler's ray scene, through the tracer `T` with the
/// compiler's own shader, or the CPU.
pub(crate) struct RayDevice<T> {
  gpu: Option<T>,
  traced_on: RayTraceDevice,
}

impl<T> RayDevice<T> {
  /// The device of `tracing`, with the tracer `start` makes of its GPU holding `scene`. `Auto` falls back to the CPU
  /// where no GPU starts, or the one started refuses the scene or fails `start`. The log names the device under `what`,
  /// the rays traced, and warns of a fallback.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend where no GPU traces rays, the GPU refuses the ray scene, or `start` fails.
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

  /// The GPU `started`, or the CPU where it did not, keeping why.
  pub(crate) fn or_cpu(started: XrfResult<Self>) -> Self {
    started.unwrap_or_else(|error| Self::on_cpu(Some(error.to_string())))
  }

  fn on_cpu(fallback: Option<String>) -> Self {
    Self {
      gpu: None,
      traced_on: RayTraceDevice::Cpu { fallback },
    }
  }

  /// The device as a report names it.
  pub(crate) fn get_traced_on(&self) -> &RayTraceDevice {
    &self.traced_on
  }

  /// The GPU's tracer, none for the CPU.
  pub(crate) fn get_gpu(&self) -> Option<&T> {
    self.gpu.as_ref()
  }
}
