use crate::progress::JobProgress;

/// Receiver of a job's progress snapshots.
///
/// Snapshots arrive already throttled, so a sink does not throttle them again. It is called from any thread, usually a
/// worker, and blocking in it blocks that worker.
pub trait ProgressSink: Send + Sync {
  fn report(&self, progress: &JobProgress);
}
