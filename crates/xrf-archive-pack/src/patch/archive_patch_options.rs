use xrf_job::JobHandle;

use crate::patch::events::ArchivePatchListener;

/// Run options of a patch, apart from [`crate::ArchivePatchConfig`], which describes what to compare.
#[derive(Default)]
pub struct ArchivePatchOptions {
  /// Handle for progress and cancellation.
  pub job: JobHandle,
  /// Receiver of the run's events, or `None` to skip producing them.
  pub listener: Option<ArchivePatchListener>,
  /// Whether the run may replace volumes of its set that the destination already holds.
  pub is_forced: bool,
  /// Whether to compare the bytes of every pair whose size and CRC32 are equal.
  ///
  /// It is off by default, because the engine trusts the same checksum. Use it for a release, or for archives whose
  /// recorded checksums may be wrong.
  pub is_verifying_payload: bool,
}

impl ArchivePatchOptions {
  /// Phase that compares the two sides, counted in entries of the target.
  pub const PHASE_COMPARE: &str = "compare";

  /// Phase that writes the added and modified entries into volumes, counted in those entries.
  pub const PHASE_PACK: &str = "pack";

  /// Returns the options reporting to and cancellable through `job`.
  pub fn with_job(self, job: JobHandle) -> Self {
    Self { job, ..self }
  }

  /// Returns the options sending events to `listener`, or to nothing.
  pub fn with_listener(self, listener: Option<ArchivePatchListener>) -> Self {
    Self { listener, ..self }
  }

  /// Returns the options with permission to replace a set the destination already holds.
  pub fn with_force(self, is_forced: bool) -> Self {
    Self { is_forced, ..self }
  }

  /// Returns the options with byte comparison of equal checksums on or off.
  pub fn with_verified_payloads(self, is_verifying_payload: bool) -> Self {
    Self {
      is_verifying_payload,
      ..self
    }
  }
}
