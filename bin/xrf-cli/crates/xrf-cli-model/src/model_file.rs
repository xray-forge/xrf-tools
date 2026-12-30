use std::path::PathBuf;

use xrf_vfs::XrayLogicalPath;

/// glTF file of a tree.
pub(crate) struct ModelFile {
  pub(crate) path: PathBuf,
  /// Place in the tree.
  pub(crate) place: XrayLogicalPath,
}

impl ModelFile {
  /// Returns the place as messages show it.
  pub(crate) fn format_place(&self) -> String {
    self.place.as_str().replace('\\', "/")
  }
}
