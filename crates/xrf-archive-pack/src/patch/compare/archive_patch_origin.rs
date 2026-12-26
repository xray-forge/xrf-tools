use std::path::PathBuf;

use serde::Serialize;
use xrf_vfs::XrayAssetContainer;

/// Volume or loose root that a comparison read entries from, listed once per report and referred to by index.
///
/// Mirrors [`XrayAssetContainer`] without its `relative_path`, which differs per entry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
// `rename_all_fields` also renames the fields of struct variants to camel case.
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchivePatchOrigin {
  /// Loose tree mounted at `root`.
  Directory { root: PathBuf },
  /// Archive volume at `path`.
  Archive { path: PathBuf },
}

impl From<&XrayAssetContainer> for ArchivePatchOrigin {
  fn from(container: &XrayAssetContainer) -> Self {
    match container {
      XrayAssetContainer::Directory { root, .. } => Self::Directory { root: root.clone() },
      XrayAssetContainer::Archive { path } => Self::Archive { path: path.clone() },
    }
  }
}
