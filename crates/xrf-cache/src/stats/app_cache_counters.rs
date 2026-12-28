use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::stats::app_cache_stats::AppCacheStats;

/// Running counts of one client's store, shared by every store opened for it.
///
/// Each count is exact, but a snapshot taken during a read or write may hold only part of it.
#[derive(Debug, Default)]
pub(crate) struct AppCacheCounters {
  /// Entries read whole, refused ones included.
  reads: AtomicU64,
  refused: AtomicU64,
  misses: AtomicU64,
  failed_reads: AtomicU64,
  read_bytes: AtomicU64,
  /// Microseconds spent deriving.
  derive_time: AtomicU64,
  writes: AtomicU64,
  failed_writes: AtomicU64,
  written_bytes: AtomicU64,
}

impl AppCacheCounters {
  pub(crate) fn count_read(&self, bytes: usize) {
    Self::add(&self.reads, 1);
    Self::add(&self.read_bytes, bytes as u64);
  }

  pub(crate) fn count_refused(&self) {
    Self::add(&self.refused, 1);
  }

  pub(crate) fn count_miss(&self) {
    Self::add(&self.misses, 1);
  }

  pub(crate) fn count_failed_read(&self) {
    Self::add(&self.failed_reads, 1);
  }

  pub(crate) fn count_derived(&self, elapsed: Duration) {
    Self::add(&self.derive_time, elapsed.as_micros() as u64);
  }

  pub(crate) fn count_write(&self, bytes: usize) {
    Self::add(&self.writes, 1);
    Self::add(&self.written_bytes, bytes as u64);
  }

  pub(crate) fn count_failed_write(&self) {
    Self::add(&self.failed_writes, 1);
  }

  /// Returns the counts as of now.
  pub(crate) fn get_stats(&self) -> AppCacheStats {
    let refused: u64 = self.refused.load(Ordering::Relaxed);

    AppCacheStats {
      hits: self.reads.load(Ordering::Relaxed).saturating_sub(refused),
      refused,
      misses: self.misses.load(Ordering::Relaxed),
      failed_reads: self.failed_reads.load(Ordering::Relaxed),
      read_bytes: self.read_bytes.load(Ordering::Relaxed),
      derive_time: Duration::from_micros(self.derive_time.load(Ordering::Relaxed)),
      writes: self.writes.load(Ordering::Relaxed),
      failed_writes: self.failed_writes.load(Ordering::Relaxed),
      written_bytes: self.written_bytes.load(Ordering::Relaxed),
    }
  }

  fn add(counter: &AtomicU64, amount: u64) {
    counter.fetch_add(amount, Ordering::Relaxed);
  }
}
