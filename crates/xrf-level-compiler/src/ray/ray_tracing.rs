use std::path::PathBuf;
use std::sync::OnceLock;

use xrf_error::XrfResult;
use xrf_renderer_core::{GpuInstanceFlags, RayQueryDevice, RayQueryDeviceDescriptor, RenderGpu};

use crate::ray::ray_backend::RayBackend;

/// Ray tracing shared by all steps and levels of a compile, on the CPU or on one GPU started with the first rays.
#[derive(Debug)]
pub struct RayTracing {
  backend: RayBackend,
  dxc: Option<PathBuf>,
  gpu: Option<RenderGpu>,
  /// Started GPU, or the error that stopped it.
  started: OnceLock<XrfResult<RayQueryDevice>>,
}

impl RayTracing {
  /// Creates tracing on `backend`, with `gpu` as its GPU or the high-performance one by default.
  ///
  /// It uses Metal on Apple platforms, D3D12 elsewhere when `dxc` gives the path of DXC's `dxcompiler.dll`, and Vulkan
  /// otherwise. The GPU starts with the first ray traced.
  pub fn new(backend: RayBackend, dxc: Option<PathBuf>, gpu: Option<RenderGpu>) -> Self {
    Self {
      backend,
      dxc,
      gpu,
      started: OnceLock::new(),
    }
  }

  /// Creates tracing on the CPU.
  pub fn on_cpu() -> Self {
    Self::new(RayBackend::Cpu, None, None)
  }

  /// Returns whether a GPU traces the rays, starting it to find out.
  pub fn is_on_gpu(&self) -> bool {
    self.backend != RayBackend::Cpu && self.start_gpu().is_ok()
  }

  pub(crate) fn get_backend(&self) -> RayBackend {
    self.backend
  }

  /// Returns the GPU, started by the first call; concurrent calls wait for it.
  ///
  /// # Errors
  ///
  /// Returns an error when no GPU traces rays, the same to every call.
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
