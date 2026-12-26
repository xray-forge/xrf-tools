use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;

use crate::patch::archive_patch_publication::ArchivePatchPublication;
use crate::patch::compare::{ArchivePatchChange, ArchivePatchOrigin};

/// Result of comparing two sides and publishing the difference.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePatchResult {
  /// Whether the run finished or was cancelled.
  pub outcome: JobOutcome,
  /// Entries only the target holds, which the patch carries.
  pub added: Vec<ArchivePatchChange>,
  /// Entries both sides hold with different payloads; the patch carries the target's.
  pub modified: Vec<ArchivePatchChange>,
  /// Number of entries that are equal on both sides.
  pub unchanged: usize,
  /// Volumes and loose roots the entries were read from, which [`crate::ArchivePatchSide::origin`] refers to by index.
  pub origins: Vec<ArchivePatchOrigin>,
  /// Number of entry pairs for which a payload was read to compute a checksum, without the reads of the optional byte
  /// comparison.
  pub payloads_read: usize,
  /// Total unpacked bytes of the added and modified target entries, known without writing. It equals the `size_source`
  /// of a finished publication.
  pub size_carried: u64,
  /// Outcome of publishing the difference.
  pub publication: ArchivePatchPublication,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Time spent mounting and comparing both sides.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub compare_duration: Duration,
  /// Time spent writing volumes, or zero when none were written.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub pack_duration: Duration,
}

impl ArchivePatchResult {
  /// Returns the number of entries the patch carries.
  pub fn get_carried_count(&self) -> usize {
    self.added.len() + self.modified.len()
  }

  /// Returns whether no entry was added or modified. Entries only the base holds are not reported.
  pub fn is_empty(&self) -> bool {
    self.get_carried_count() == 0
  }
}
