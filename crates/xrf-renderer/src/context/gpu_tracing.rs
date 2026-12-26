use crate::context::gpu_requirements::can_trace;

/// Whether a GPU can trace rays against the scene's geometry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GpuTracing {
  Available,
  Unavailable,
}

impl GpuTracing {
  /// Returns the ray tracing support of `device`.
  pub(crate) fn of(device: &wgpu::Device) -> Self {
    if can_trace(device) {
      Self::Available
    } else {
      Self::Unavailable
    }
  }

  pub(crate) fn is_available(self) -> bool {
    self == Self::Available
  }
}
