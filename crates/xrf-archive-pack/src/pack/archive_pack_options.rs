use xrf_job::JobHandle;

use crate::pack::events::ArchivePackListener;

/// Run options of a pack, apart from [`crate::ArchivePackConfig`], which describes what to pack and is saved to files.
#[derive(Default)]
pub struct ArchivePackOptions {
  /// Handle for progress and cancellation.
  pub job: JobHandle,
  /// Receiver of the run's events, or `None` to skip producing them and recording the names of skipped files.
  pub listener: Option<ArchivePackListener>,
  /// Whether the run may replace volumes of its set that the destination already holds.
  pub is_forced: bool,
}

impl ArchivePackOptions {
  /// Phase that walks the source tree and selects what to pack.
  pub const PHASE_COLLECT: &str = "collect";

  /// Phase that writes payloads into volumes.
  pub const PHASE_WRITE: &str = "write";

  /// Phase that closes the last volume and names the set.
  pub const PHASE_FINALIZE: &str = "finalize";

  /// Returns the options reporting to and cancellable through `job`.
  pub fn with_job(self, job: JobHandle) -> Self {
    Self { job, ..self }
  }

  /// Returns the options sending events to `listener`, or to nothing.
  pub fn with_listener(self, listener: Option<ArchivePackListener>) -> Self {
    Self { listener, ..self }
  }

  /// Returns the options with permission to replace a set the destination already holds.
  pub fn with_force(self, is_forced: bool) -> Self {
    Self { is_forced, ..self }
  }
}
