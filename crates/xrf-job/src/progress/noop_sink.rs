use crate::progress::{JobProgress, ProgressSink};

/// Discards every snapshot, for a job nobody watches.
#[derive(Default)]
pub struct NoopSink;

impl ProgressSink for NoopSink {
  fn report(&self, _: &JobProgress) {}
}
