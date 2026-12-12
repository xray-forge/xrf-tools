use std::path::Path;

use crate::ray::ray_backend::RayBackend;
#[cfg(feature = "gpu")]
use crate::ray::ray_device::RayDevice;
use crate::ray::ray_gpu::RayGpu;

/// What traces a compiler's rays: the backend, and for the GPU backend with which DXC and on which GPU.
#[derive(Clone, Copy, Debug)]
pub struct RayTracing<'a> {
  pub backend: RayBackend,
  /// DXC's `dxcompiler.dll`, with which the GPU backend traces on D3D12; Vulkan alone without it.
  pub dxc: Option<&'a Path>,
  /// The GPU the GPU backend traces on; the high-performance one without it.
  pub gpu: Option<RayGpu>,
}

impl RayTracing<'_> {
  /// The name of the GPU the rays would trace on, none where they trace on the CPU: the backend is the CPU, the build
  /// has no GPU backend, or no GPU traces rays. It starts a device to tell, so a caller running many compiles asks once.
  pub fn find_gpu(&self) -> Option<String> {
    if self.backend == RayBackend::Cpu {
      return None;
    }

    #[cfg(feature = "gpu")]
    {
      RayDevice::open_gpu(self).ok().map(|device| device.name)
    }

    #[cfg(not(feature = "gpu"))]
    {
      None
    }
  }
}
