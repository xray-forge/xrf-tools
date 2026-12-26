use serde::Serialize;

use crate::pack::ArchivePackResult;

/// Outcome of publishing a patch, serialized with a `kind` tag.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchivePatchPublication {
  /// Nothing was written, because the run only compared or was cancelled before publishing.
  Compared,
  /// Nothing was written, because no entry was added or modified.
  Unnecessary,
  /// Volumes were written, or a write was started; the result says whether it finished.
  Published(ArchivePackResult),
}

impl ArchivePatchPublication {
  /// Returns the pack result when a write was started.
  pub fn get_published(&self) -> Option<&ArchivePackResult> {
    match self {
      Self::Published(result) => Some(result),
      Self::Compared | Self::Unnecessary => None,
    }
  }

  /// Returns whether a write was started, even if it was cancelled.
  pub fn is_published(&self) -> bool {
    matches!(self, Self::Published(_))
  }
}
