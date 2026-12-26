use serde::Serialize;
use xrf_fs::format_portable_path;
use xrf_vfs::{XrayAssetContainer, XrayShadowingEntry};

/// One engine path the set holds more than once.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveVerifyOverrideReport {
  logical_path: String,
  /// Location of the copy a lookup reaches.
  container: String,
  /// Locations of the copies behind it, in precedence order.
  hidden: Vec<String>,
}

impl ArchiveVerifyOverrideReport {
  /// Formats the location of a container with a portable path.
  fn format_portable_container(container: &XrayAssetContainer) -> String {
    match container {
      XrayAssetContainer::Directory { root, relative_path } => format_portable_path(root.join(relative_path)),
      XrayAssetContainer::Archive { path } => format_portable_path(path),
    }
  }
}

impl From<&XrayShadowingEntry> for ArchiveVerifyOverrideReport {
  fn from(entry: &XrayShadowingEntry) -> Self {
    Self {
      container: Self::format_portable_container(entry.get_asset().get_container()),
      hidden: entry
        .shadowed
        .iter()
        .map(|copy| Self::format_portable_container(copy.asset.get_container()))
        .collect(),
      logical_path: entry.get_logical_path().to_string(),
    }
  }
}
