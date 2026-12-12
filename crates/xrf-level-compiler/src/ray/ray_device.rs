use xrf_error::XrfResult;

use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_tracing::RayTracing;

/// What traces a compiler's rays once started: a GPU holding the compiler's ray scene, or the CPU.
pub(crate) struct RayDevice {
  #[cfg(feature = "gpu")]
  gpu: Option<crate::ray::gpu::ray_gpu_tracer::RayGpuTracer>,
}

impl RayDevice {
  /// Starts the device `tracing` names, a GPU with `scene` uploaded. `Auto` falls back to the CPU where the GPU does
  /// not start, logging it under `what`, the rays traced.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend where this build has none, no GPU traces rays, or the GPU refuses the ray
  /// scene.
  pub(crate) fn start(tracing: &RayTracing<'_>, scene: RayScene<'_>, what: &str) -> XrfResult<Self> {
    if tracing.backend == RayBackend::Cpu {
      return Ok(Self::on_cpu());
    }

    match Self::start_gpu(tracing, scene, what) {
      Ok(device) => Ok(device),
      Err(error) if tracing.backend == RayBackend::Auto => {
        log::info!("Tracing {what} on the CPU: {error}");

        Ok(Self::on_cpu())
      }
      Err(error) => Err(error),
    }
  }

  /// The GPU `tracing` names, the high-performance one without it, with `scene` on it.
  #[cfg(feature = "gpu")]
  fn start_gpu(tracing: &RayTracing<'_>, scene: RayScene<'_>, _what: &str) -> XrfResult<Self> {
    use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;

    Ok(Self {
      gpu: Some(RayGpuTracer::new(
        Self::open_gpu(tracing)?,
        scene.tracer,
        scene.shadows,
      )?),
    })
  }

  /// The device of the GPU `tracing` names, the high-performance one without it.
  ///
  /// # Errors
  ///
  /// Returns an error where no GPU traces rays.
  #[cfg(feature = "gpu")]
  pub(crate) fn open_gpu(tracing: &RayTracing<'_>) -> XrfResult<xrf_renderer_core::RayQueryDevice> {
    use xrf_renderer_core::{GpuInstanceFlags, RayQueryDevice, RayQueryDeviceDescriptor, RenderGpu};

    RayQueryDevice::request(RayQueryDeviceDescriptor {
      dxc: tracing.dxc,
      gpu: tracing.gpu.map(RenderGpu::from),
      flags: if cfg!(test) {
        GpuInstanceFlags::read_for_tests()
      } else {
        GpuInstanceFlags::read()
      },
    })
  }

  /// Refused: this build has no GPU backend.
  #[cfg(not(feature = "gpu"))]
  fn start_gpu(tracing: &RayTracing<'_>, scene: RayScene<'_>, what: &str) -> XrfResult<Self> {
    let _ = (tracing, scene);

    Err(xrf_error::XrfError::invalid(format!(
      "This build traces {what} on the CPU alone; its GPU backend is the `gpu` feature"
    )))
  }

  /// The CPU.
  fn on_cpu() -> Self {
    Self {
      #[cfg(feature = "gpu")]
      gpu: None,
    }
  }

  /// The name of the GPU tracing, none for the CPU.
  pub(crate) fn get_name(&self) -> Option<String> {
    #[cfg(feature = "gpu")]
    {
      self.gpu.as_ref().map(|gpu| gpu.get_name().to_owned())
    }

    #[cfg(not(feature = "gpu"))]
    {
      None
    }
  }

  /// The GPU's tracer, none for the CPU.
  #[cfg(feature = "gpu")]
  pub(crate) fn get_gpu(&self) -> Option<&crate::ray::gpu::ray_gpu_tracer::RayGpuTracer> {
    self.gpu.as_ref()
  }
}
