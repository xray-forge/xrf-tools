use std::path::{Path, PathBuf};

/// Entry of a [`crate::source::directory::XrayAssetIndex`]: an engine identity with the file it came from, borrowed so
/// a lookup copies nothing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct IndexedAsset<'a> {
  pub(crate) relative_path: &'a Path,
  pub(crate) logical_path: &'a str,
  pub(crate) root: &'a Path,
}

impl IndexedAsset<'_> {
  /// Returns the engine identity: a lower-case, backslash-separated path, not a filesystem one.
  pub(crate) fn logical_path(&self) -> &str {
    self.logical_path
  }

  /// Returns the root-relative filesystem path.
  pub(crate) fn relative_path(&self) -> &Path {
    self.relative_path
  }

  /// Returns the filesystem path, joined to the indexed root.
  pub(crate) fn absolute_path(&self) -> PathBuf {
    self.root.join(self.relative_path)
  }
}
