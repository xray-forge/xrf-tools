use xrf_error::XrfResult;
use xrf_renderer_core::{GpuInstanceFlags, RayQueryDevice, RayQueryDeviceDescriptor};

use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;
use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_tracing::RayTracing;

/// What traces a compiler's rays once started: a GPU holding the compiler's ray scene, or the CPU.
pub(crate) struct RayDevice {
  gpu: Option<RayGpuTracer>,
}

impl RayDevice {
  /// Starts the device `tracing` names, a GPU with `scene` uploaded. `Auto` falls back to the CPU where the GPU does
  /// not start, logging it under `what`, the rays traced.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend where no GPU traces rays, or the GPU refuses the ray
  /// scene or the tracer's shader.
  pub(crate) fn start(tracing: &RayTracing<'_>, scene: RayScene<'_>, what: &str) -> XrfResult<Self> {
    Ok(Self {
      gpu: Self::start_gpu(tracing, scene, what, RayGpuTracer::new)?,
    })
  }

  /// What `start` makes, such as a lighter with a shader of its own, of the GPU `tracing` names with `scene` uploaded;
  /// none for the CPU. `Auto` falls back to the CPU where the GPU does not start or `start` fails on it, logging it
  /// under `what`, the rays traced.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend where no GPU traces rays, the GPU refuses the ray scene, or `start` fails.
  pub(crate) fn start_gpu<T>(
    tracing: &RayTracing<'_>,
    scene: RayScene<'_>,
    what: &str,
    start: impl FnOnce(RayGpuScene) -> XrfResult<T>,
  ) -> XrfResult<Option<T>> {
    if tracing.backend == RayBackend::Cpu {
      return Ok(None);
    }

    match Self::open_gpu(tracing)
      .and_then(|device| RayGpuScene::new(device, scene.tracer, scene.shadows))
      .and_then(start)
    {
      Ok(started) => Ok(Some(started)),
      Err(error) if tracing.backend == RayBackend::Auto => {
        log::info!("Tracing {what} on the CPU: {error}");

        Ok(None)
      }
      Err(error) => Err(error),
    }
  }

  /// The device of the GPU `tracing` names, the high-performance one without it.
  ///
  /// # Errors
  ///
  /// Returns an error where no GPU traces rays.
  pub(crate) fn open_gpu(tracing: &RayTracing<'_>) -> XrfResult<RayQueryDevice> {
    RayQueryDevice::request(RayQueryDeviceDescriptor {
      dxc: tracing.dxc,
      gpu: tracing.gpu,
      flags: if cfg!(test) {
        GpuInstanceFlags::read_for_tests()
      } else {
        GpuInstanceFlags::read()
      },
    })
  }

  /// The name of the GPU tracing, none for the CPU.
  pub(crate) fn get_name(&self) -> Option<String> {
    self.gpu.as_ref().map(|gpu| gpu.scene.get_name().to_owned())
  }

  /// The GPU's tracer, none for the CPU.
  pub(crate) fn get_gpu(&self) -> Option<&RayGpuTracer> {
    self.gpu.as_ref()
  }
}
