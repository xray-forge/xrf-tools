#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "reads the queue's clock calibration through wgpu-hal's raw D3D12 queue"
  )
)]

use std::time::{Duration, Instant};

/// Where the GPU's timestamps fall on the CPU's clock: one GPU tick and the instant it was read at, and the GPU's ticks
/// a second. Only D3D12 reads one (`ID3D12CommandQueue::GetClockCalibration`): wgpu enables no calibrated timestamps
/// on Vulkan and correlates none on Metal, so a GPU stamp cannot be placed on the CPU's clock there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GpuClockCalibration {
  /// A GPU timestamp, in the queue's ticks.
  pub tick: u64,
  /// When the GPU's clock read `tick`.
  pub at: Instant,
  /// The GPU timestamp's ticks a second.
  pub frequency: u64,
}

impl GpuClockCalibration {
  /// How long a calibration is kept before it is read again: the two clocks drift apart by parts in a million, a
  /// microsecond a second at most.
  pub(crate) const KEPT: Duration = Duration::from_secs(1);

  /// Reads where `queue`'s clock stands against the CPU's now; none on a backend that cannot tell.
  pub(crate) fn read(queue: &wgpu::Queue) -> Option<Self> {
    #[cfg(windows)]
    return Self::read_dx12(queue);

    #[cfg(not(windows))]
    {
      let _ = queue;

      None
    }
  }

  /// Whether the timestamps a query resolves tick at the calibrated rate, `period` milliseconds a tick as the queue
  /// tells: not where wgpu normalises them to nanoseconds.
  pub(crate) fn is_ticking_at(&self, period: f32) -> bool {
    (f64::from(period) * self.frequency as f64 / 1000.0 - 1.0).abs() < 1e-3
  }

  /// The instant the GPU's clock read `tick`, earlier or later than the calibration's own.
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

  /// D3D12's calibration: the queue's tick and the performance counter read together, the counter placed on
  /// `Instant`'s clock by reading both again at once.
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
