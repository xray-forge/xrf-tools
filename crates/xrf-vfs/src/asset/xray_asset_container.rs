use std::path::PathBuf;

use serde::Serialize;
use xrf_fs::format_path;

/// Physical container of a located asset.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum XrayAssetContainer {
  /// Loose file at `relative_path` below `root`; the root identifies the winning overlay.
  Directory { root: PathBuf, relative_path: PathBuf },
  /// Archive entry; `path` is the volume file that holds this copy, not the root of its set.
  Archive { path: PathBuf },
}

impl XrayAssetContainer {
  /// Renders the container for display; the text is not usable as an address.
  pub fn format(&self) -> String {
    match self {
      Self::Directory { root, .. } => root.display().to_string(),
      Self::Archive { path } => format!("{} (archive)", format_path(path)),
    }
  }
}
