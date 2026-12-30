#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "keeps the device Direct3D removed, through wgpu-hal's raw one, and counts the references to it"
  )
)]

use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::Graphics::Direct3D12::ID3D12Device;

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_removal::GpuRemoval;

/// Device that Direct3D 12 removed, watched until nothing else holds it.
///
/// Direct3D 12 has one device per graphics card in a process and starts no other while anything holds the one it
/// removed. Loads queued before the loss hold it until they end. A second watcher of the device would count as a holder.
pub(crate) struct LostDevice {
  #[cfg(windows)]
  removed: ID3D12Device,
  since: Instant,
  /// Keeps Direct3D 12 loaded until the device is released, so it is the last field.
  _instance: wgpu::Instance,
}

impl LostDevice {
  /// Longest time to wait for the last holder, as a software adapter takes seconds to free a renderer's pipelines.
  pub(crate) const WAIT_MOST: Duration = Duration::from_secs(30);

  /// Starts watching the device of `context`, which may be dropped then. Returns `None` unless Direct3D 12 removed it,
  /// since a new device starts beside any other.
  pub(crate) fn watch(context: &GpuContext) -> Option<Self> {
    GpuRemoval::describe(&context.device)?;

    Some(Self {
      #[cfg(windows)]
      removed: Self::get_raw(&context.device)?,
      since: Instant::now(),
      _instance: context.instance.clone(),
    })
  }

  /// Returns how long the device is watched at `now`.
  pub(crate) fn get_age(&self, now: Instant) -> Duration {
    now.saturating_duration_since(self.since)
  }

  /// Returns whether anything else holds the device, so that no new one can start.
  #[cfg(windows)]
  pub(crate) fn is_held(&self) -> bool {
    Self::count_references(&self.removed) > 1
  }

  #[cfg(not(windows))]
  pub(crate) fn is_held(&self) -> bool {
    false
  }

  #[cfg(windows)]
  fn get_raw(device: &wgpu::Device) -> Option<ID3D12Device> {
    // SAFETY: the raw device is only retained, and `_instance` keeps its library loaded until it is released.
    let hal = unsafe { device.as_hal::<wgpu::hal::api::Dx12>() }?;

    Some(hal.raw_device().clone())
  }

  /// Returns the number of references to `device`, this one included.
  #[cfg(windows)]
  fn count_references(device: &ID3D12Device) -> u32 {
    use windows::core::{IUnknown, IUnknown_Vtbl, Interface};

    let unknown: &IUnknown = device.into();
    let table: &IUnknown_Vtbl = Interface::vtable(unknown);

    // SAFETY: the device is live, and the reference added is released at once.
    unsafe {
      (table.AddRef)(unknown.as_raw());
      (table.Release)(unknown.as_raw())
    }
  }
}
