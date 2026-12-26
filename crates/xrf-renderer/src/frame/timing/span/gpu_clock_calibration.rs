#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "reads the queue's clock calibration through wgpu-hal's raw D3D12 queue"
  )
)]

use std::time::{Duration, Instant};

/// Mapping of GPU timestamps to the CPU clock: one GPU tick, the instant it was read at, and the tick rate.
///
/// Only D3D12 provides it (`ID3D12CommandQueue::GetClockCalibration`): wgpu enables no calibrated timestamps on Vulkan
/// and correlates none on Metal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GpuClockCalibration {
  /// GPU timestamp in the queue's ticks.
  pub tick: u64,
  /// Instant at which the GPU clock read `tick`.
  pub at: Instant,
  /// GPU timestamp ticks per second.
  pub frequency: u64,
}

impl GpuClockCalibration {
  /// Time before a calibration is renewed; the clocks drift apart by at most a microsecond per second.
  pub(crate) const KEPT: Duration = Duration::from_secs(1);

  /// Reads the calibration of `queue`'s clock, or `None` on a backend without one.
  pub(crate) fn read(queue: &wgpu::Queue) -> Option<Self> {
    #[cfg(windows)]
    return Self::read_dx12(queue);

    #[cfg(not(windows))]
    {
      let _ = queue;

      None
    }
  }

  /// Returns whether query timestamps, at `period` milliseconds per tick, use the calibrated rate; they do not where
  /// wgpu normalises them to nanoseconds.
  pub(crate) fn is_ticking_at(&self, period: f32) -> bool {
    (f64::from(period) * self.frequency as f64 / 1000.0 - 1.0).abs() < 1e-3
  }

  /// Returns the instant at which the GPU clock read `tick`, before or after the calibration.
  pub(crate) fn get_instant(&self, tick: u64) -> Option<Instant> {
    let frequency: f64 = self.frequency as f64;

    if tick >= self.tick {
      self
        .at
        .checked_add(Duration::from_secs_f64((tick - self.tick) as f64 / frequency))
    } else {
      self
        .at
        .checked_sub(Duration::from_secs_f64((self.tick - tick) as f64 / frequency))
    }
  }

  /// Reads D3D12's calibration: the queue's tick and a performance counter value taken together.
  ///
  /// The counter is converted to an `Instant` by reading both clocks again side by side.
  #[cfg(windows)]
  fn read_dx12(queue: &wgpu::Queue) -> Option<Self> {
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

    // SAFETY: the raw queue is only queried here, never retained or changed, so wgpu's own state is untouched.
    let hal = unsafe { queue.as_hal::<wgpu::hal::api::Dx12>() }?;
    let raw = hal.as_raw();
    // SAFETY: a read of the live queue's timestamp rate.
    let frequency: u64 = unsafe { raw.GetTimestampFrequency() }.ok()?;
    let mut tick: u64 = 0;
    let mut counter: u64 = 0;

    // SAFETY: both pointers name live, writable integers of the types D3D12 fills.
    unsafe { raw.GetClockCalibration(&raw mut tick, &raw mut counter) }.ok()?;

    let now: Instant = Instant::now();
    let mut now_counter: i64 = 0;
    let mut counter_frequency: i64 = 0;

    // SAFETY: plain reads of the performance counter into live, writable integers.
    unsafe { QueryPerformanceCounter(&raw mut now_counter) }.ok()?;
    // SAFETY: as above.
    unsafe { QueryPerformanceFrequency(&raw mut counter_frequency) }.ok()?;

    let behind: u64 = u64::try_from(now_counter).ok()?.saturating_sub(counter);
    let counter_frequency: f64 = counter_frequency as f64;

    if frequency == 0 || counter_frequency <= 0.0 {
      return None;
    }

    Some(Self {
      tick,
      at: now.checked_sub(Duration::from_secs_f64(behind as f64 / counter_frequency))?,
      frequency,
    })
  }
}
