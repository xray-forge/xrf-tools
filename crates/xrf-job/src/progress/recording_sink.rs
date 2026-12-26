use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::progress::{JobProgress, ProgressSink};

/// Keeps every snapshot, for tests that check what a job reported and how often.
#[derive(Default)]
pub struct RecordingSink {
  reported: Mutex<Vec<JobProgress>>,
}

impl RecordingSink {
  /// Returns every snapshot so far, in the order received.
  pub fn list_reported(&self) -> Vec<JobProgress> {
    self.lock().clone()
  }

  /// Takes every snapshot so far, leaving the sink empty.
  pub fn take_reported(&self) -> Vec<JobProgress> {
    std::mem::take(&mut *self.lock())
  }

  /// Locks the snapshots, ignoring poisoning so a test can read what came before a panic.
  fn lock(&self) -> MutexGuard<'_, Vec<JobProgress>> {
    self.reported.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl ProgressSink for RecordingSink {
  fn report(&self, progress: &JobProgress) {
    self.lock().push(progress.clone());
  }
}
