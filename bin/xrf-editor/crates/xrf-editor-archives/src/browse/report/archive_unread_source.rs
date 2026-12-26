use std::path::PathBuf;

use serde::Serialize;
use xrf_vfs::XraySkippedMount;

/// Source of the mount plan that could not be opened, so the search does not cover it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveUnreadSource {
  /// Path of the source.
  pub path: PathBuf,
  /// Origin in the mount plan, such as an `fsgame.ltx` alias.
  pub origin: String,
  /// Reason the source could not be opened.
  pub reason: String,
}

impl From<&XraySkippedMount> for ArchiveUnreadSource {
  fn from(skipped: &XraySkippedMount) -> Self {
    Self {
      origin: skipped.origin.clone(),
      path: skipped.path.clone(),
      reason: skipped.reason.clone(),
    }
  }
}
