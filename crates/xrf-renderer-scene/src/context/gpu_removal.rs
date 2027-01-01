#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "asks Direct3D why it removed the device, through wgpu-hal's raw one"
  )
)]

/// Removal of a device by Direct3D 12, which tells more of the reason than wgpu passes on. Other APIs tell nothing.
pub(crate) struct GpuRemoval;

impl GpuRemoval {
  /// Describes why `device` was removed, or returns `None` where nothing is known.
  #[cfg(windows)]
  pub(crate) fn describe(device: &wgpu::Device) -> Option<String> {
    // SAFETY: the raw device is only asked for its state here, never retained or changed.
    let hal = unsafe { device.as_hal::<wgpu::hal::api::Dx12>() }?;
    // SAFETY: the call reads the live device's state, which it keeps after its removal.
    let error: windows::core::Error = unsafe { hal.raw_device().GetDeviceRemovedReason() }.err()?;

    Some(Self::describe_code(error.code().0.cast_unsigned()))
  }

  #[cfg(not(windows))]
  pub(crate) fn describe(_device: &wgpu::Device) -> Option<String> {
    None
  }

  /// Has Direct3D remove `device`, and returns whether it did.
  #[cfg(windows)]
  pub(crate) fn remove(device: &wgpu::Device) -> bool {
    use windows::Win32::Graphics::Direct3D12::ID3D12Device5;
    use windows::core::Interface;

    // SAFETY: the raw device is only told to remove itself, which wgpu meets as it does any removal.
    let Some(hal) = (unsafe { device.as_hal::<wgpu::hal::api::Dx12>() }) else {
      return false;
    };

    hal
      .raw_device()
      .cast::<ID3D12Device5>()
      // SAFETY: the call takes nothing, and leaves the device's objects valid to release.
      .map(|device| unsafe { device.RemoveDevice() })
      .is_ok()
  }

  #[cfg(not(windows))]
  pub(crate) fn remove(_device: &wgpu::Device) -> bool {
    false
  }

  /// Describes the DXGI error `code`.
  #[cfg(any(windows, test))]
  pub(crate) fn describe_code(code: u32) -> String {
    let reason: &str = match code {
      0x887A_0001 => "the application made an invalid call",
      0x887A_0005 => "the GPU was removed, or its driver updated",
      0x887A_0006 => "the GPU hung on the application's commands",
      0x887A_0007 => "the GPU was reset, perhaps for another application's commands",
      0x887A_0020 => "the driver failed inside",
      0x8007_000E => "memory ran out",
      _ => "the driver gives no known reason",
    };

    format!("{reason} ({code:#010X})")
  }
}
