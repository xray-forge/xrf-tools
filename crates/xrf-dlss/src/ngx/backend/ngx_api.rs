#[cfg(windows)]
use wgpu::hal::api::Dx12;
use wgpu::hal::api::Vulkan;

/// Graphics API of the device NGX runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NgxApi {
  Vulkan,
  #[cfg(windows)]
  D3d12,
}

impl NgxApi {
  /// Returns the API of `device`, or `None` when NGX does not support it.
  pub(crate) fn of(device: &wgpu::Device) -> Option<Self> {
    // SAFETY: the raw device is only asked whether it is there, and its guard dropped at once.
    if unsafe { device.as_hal::<Vulkan>() }.is_some() {
      return Some(Self::Vulkan);
    }

    // SAFETY: as above.
    #[cfg(windows)]
    if unsafe { device.as_hal::<Dx12>() }.is_some() {
      return Some(Self::D3d12);
    }

    None
  }
}
