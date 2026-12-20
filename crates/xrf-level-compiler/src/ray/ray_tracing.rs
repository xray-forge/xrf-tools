use std::path::PathBuf;
use std::sync::OnceLock;

use xrf_error::XrfResult;
use xrf_renderer_core::{GpuInstanceFlags, RayQueryDevice, RayQueryDeviceDescriptor, RenderGpu};

use crate::ray::ray_backend::RayBackend;

/// What traces a compile's rays: the CPU, or one GPU started where the first rays are traced and shared by every step
/// after, at once too. A compile holds one for all its steps and levels, so that one choice holds for all of it.
#[derive(Debug)]
pub struct RayTracing {
  backend: RayBackend,
  dxc: Option<PathBuf>,
  gpu: Option<RenderGpu>,
  /// The GPU, or why none traces rays, once asked for.
  started: OnceLock<XrfResult<RayQueryDevice>>,
}

impl RayTracing {
  /// Tracing on `backend`, its GPU the one `gpu` names, or the high-performance one without it: on Metal on Apple
  /// platforms; elsewhere on D3D12 where `dxc` gives DXC's `dxcompiler.dll`, else on Vulkan. Nothing starts before a
  /// ray is traced.
  pub fn new(backend: RayBackend, dxc: Option<PathBuf>, gpu: Option<RenderGpu>) -> Self {
    Self {
      backend,
      dxc,
      gpu,
      started: OnceLock::new(),
    }
  }

  /// Tracing on the CPU.
  pub fn on_cpu() -> Self {
    Self::new(RayBackend::Cpu, None, None)
  }

  /// Whether a GPU traces the rays, starting it to tell.
  pub fn is_on_gpu(&self) -> bool {
    self.backend != RayBackend::Cpu && self.start_gpu().is_ok()
  }

  pub(crate) fn get_backend(&self) -> RayBackend {
    self.backend
  }

  /// The GPU, started by the first call; a call made meanwhile waits for it.
  ///
  /// # Errors
  ///
  /// Returns an error where no GPU traces rays, the same one to every call.
  pub(crate) fn start_gpu(&self) -> XrfResult<&RayQueryDevice> {
    self
      .started
      .get_or_init(|| {
        RayQueryDevice::request(RayQueryDeviceDescriptor {
          dxc: self.dxc.as_deref(),
          gpu: self.gpu,
          flags: if cfg!(test) {
            GpuInstanceFlags::read_for_tests()
          } else {
            GpuInstanceFlags::read()
          },
        })
      })
      .as_ref()
      .map_err(Clone::clone)
  }
}
