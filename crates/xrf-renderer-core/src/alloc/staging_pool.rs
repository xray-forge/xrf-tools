use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::alloc::idle_staging::IdleStaging;

/// Mapped staging buffers whose copies the GPU finished, ready to be written again.
#[derive(Debug, Default)]
pub(super) struct StagingPool {
  idle: Mutex<Vec<IdleStaging>>,
}

impl StagingPool {
  /// Smallest buffer made, in bytes.
  const SMALLEST: u64 = 64 * 1024;
  /// Largest buffer kept for another upload, in bytes; few uploads could fill a larger one.
  const LARGEST_KEPT: u64 = 16 * 1024 * 1024;
  /// Most bytes kept idle, about what loads may hold staged at once.
  const MOST_KEPT: u64 = 256 * 1024 * 1024;
  /// Time a buffer stays idle before it is let go.
  const KEPT: Duration = Duration::from_secs(2);

  /// Returns the size of the buffer to make for `size` bytes, rounded up by at most a quarter so uploads of similar
  /// sizes share buffers. One too large to be kept takes its own size, so it stays within the device's limit.
  pub(super) fn get_capacity(size: u64) -> u64 {
    if size > Self::LARGEST_KEPT {
      return size;
    }

    let size: u64 = size.max(Self::SMALLEST);

    size.next_multiple_of(size.next_power_of_two() / 8)
  }

  /// Takes the smallest idle buffer that holds `size` bytes and is at most twice the size made for them.
  pub(super) fn take(&self, size: u64) -> Option<wgpu::Buffer> {
    let most: u64 = Self::get_capacity(size) * 2;
    let mut idle: MutexGuard<'_, Vec<IdleStaging>> = self.lock();
    let (index, _) = idle
      .iter()
      .enumerate()
      .filter(|(_, staging)| (size..=most).contains(&staging.buffer.size()))
      .min_by_key(|(_, staging)| staging.buffer.size())?;

    Some(idle.swap_remove(index).buffer)
  }

  /// Keeps a mapped `buffer` for another upload.
  pub(super) fn put(&self, buffer: wgpu::Buffer) {
    self.lock().push(IdleStaging {
      buffer,
      since: Instant::now(),
    });
  }

  /// Takes one buffer to let go of at `now`: a large one at once, any other after `KEPT`, or the longest idle while
  /// more than `MOST_KEPT` is.
  pub(super) fn take_stale(&self, now: Instant) -> Option<wgpu::Buffer> {
    let mut idle: MutexGuard<'_, Vec<IdleStaging>> = self.lock();
    let is_over: bool = idle.iter().map(|staging| staging.buffer.size()).sum::<u64>() > Self::MOST_KEPT;
    let index: usize = idle
      .iter()
      .position(|staging| staging.buffer.size() > Self::LARGEST_KEPT)
      .or_else(|| {
        let (index, oldest) = idle.iter().enumerate().min_by_key(|(_, staging)| staging.since)?;

        (is_over || now.saturating_duration_since(oldest.since) >= Self::KEPT).then_some(index)
      })?;

    Some(idle.swap_remove(index).buffer)
  }

  fn lock(&self) -> MutexGuard<'_, Vec<IdleStaging>> {
    self.idle.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
