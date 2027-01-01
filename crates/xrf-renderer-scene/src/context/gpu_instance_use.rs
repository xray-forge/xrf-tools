/// Purpose of a backend instance: listing GPUs, drawing on a hardware GPU with DLSS ready, or drawing on a software
/// adapter (WARP on D3D12).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GpuInstanceUse {
  Listing,
  Hardware,
  Software,
}

impl GpuInstanceUse {
  /// Returns whether the instance is ready for DLSS.
  pub(crate) fn is_upscaled(self) -> bool {
    self == Self::Hardware
  }

  /// Returns whether the backend's software adapter is requested.
  pub(crate) fn is_fallback(self) -> bool {
    self == Self::Software
  }
}
