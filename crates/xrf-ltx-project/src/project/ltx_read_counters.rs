use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::project::LtxReadCountersSnapshot;

/// Counters of a project's reads and parses.
#[derive(Debug, Default)]
pub(crate) struct LtxReadCounters {
  bytes_read: AtomicU64,
  reads: AtomicU64,
  parses: AtomicU64,
  include_scans: AtomicU64,
  resolutions: AtomicU64,
}

impl LtxReadCounters {
  /// Creates counters shared between a project and its sources.
  pub(crate) fn new_shared() -> Arc<Self> {
    Arc::new(Self::default())
  }

  /// Records one config read from the mounted sources.
  pub(crate) fn record_read(&self, bytes: u64) {
    self.reads.fetch_add(1, Ordering::Relaxed);
    self.bytes_read.fetch_add(bytes, Ordering::Relaxed);
  }

  /// Records one parse of a config into a document.
  pub(crate) fn record_parse(&self) {
    self.parses.fetch_add(1, Ordering::Relaxed);
  }

  /// Records one request for a config's include list.
  pub(crate) fn record_include_scan(&self) {
    self.include_scans.fetch_add(1, Ordering::Relaxed);
  }

  /// Records one root resolved, with includes merged and inheritance flattened.
  pub(crate) fn record_resolution(&self) {
    self.resolutions.fetch_add(1, Ordering::Relaxed);
  }

  /// Returns the counts so far.
  pub(crate) fn get_snapshot(&self) -> LtxReadCountersSnapshot {
    LtxReadCountersSnapshot {
      bytes_read: self.bytes_read.load(Ordering::Relaxed),
      include_scans: self.include_scans.load(Ordering::Relaxed),
      parses: self.parses.load(Ordering::Relaxed),
      reads: self.reads.load(Ordering::Relaxed),
      resolutions: self.resolutions.load(Ordering::Relaxed),
    }
  }
}
