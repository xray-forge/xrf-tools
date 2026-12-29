#![cfg_attr(
  windows,
  expect(unsafe_code, reason = "makes the raw D3D12 queue wait for a fence before a present")
)]

use std::time::Instant;

#[cfg(windows)]
use crate::frame::timing::pacing::present_fence::PresentFence;

/// Holds presents until a set time, so a frame the GPU finishes early is not shown early.
///
/// Only D3D12 can hold them; on other backends a frame is shown once the GPU finishes it.
#[derive(Default)]
pub(crate) struct PresentTimer {
  /// Fence the presents wait for, created by the first hold.
  #[cfg(windows)]
  fence: Option<PresentFence>,
  /// Whether a hold failed on this GPU, which is logged once and ends them.
  #[cfg(windows)]
  is_refused: bool,
}

impl PresentTimer {
  /// Makes `queue` wait until `at` before running anything submitted or presented after this call, and returns whether
  /// it will.
  pub(crate) fn hold(&mut self, queue: &wgpu::Queue, at: Instant) -> bool {
    #[cfg(windows)]
    return self.hold_dx12(queue, at);

    #[cfg(not(windows))]
    {
      let _ = (queue, at);

      false
    }
  }

  #[cfg(windows)]
  fn hold_dx12(&mut self, queue: &wgpu::Queue, at: Instant) -> bool {
    if self.is_refused {
      return false;
    }

    // SAFETY: the raw queue is only given a wait, which a thread always ends, and is not kept past this call.
    let Some(hal) = (unsafe { queue.as_hal::<wgpu::hal::api::Dx12>() }) else {
      return false;
    };
    let held: windows::core::Result<()> = match &mut self.fence {
      Some(fence) => fence.hold(hal.as_raw(), at),
      None => PresentFence::new(queue, hal.as_raw()).and_then(|fence| self.fence.insert(fence).hold(hal.as_raw(), at)),
    };

    if let Err(error) = held {
      log::warn!("Frames are shown as they finish, as presents cannot be held: {error}");
      self.is_refused = true;
    }

    !self.is_refused
  }
}
