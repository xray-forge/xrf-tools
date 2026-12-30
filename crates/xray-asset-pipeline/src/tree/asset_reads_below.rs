use xrf_error::XrfResult;
use xrf_fs::{FileSource, HostRelativePath, format_path, format_portable_path};
use xrf_vfs::XrayLogicalPath;

use crate::tree::asset_reads::AssetReads;

/// Reader of the files of an [`AssetReads`] tree below one directory, such as `textures` for a level's compile. Each
/// read is recorded in the [`AssetReads`].
pub(crate) struct AssetReadsBelow<'r, 'a> {
  reads: &'r AssetReads<'a>,
  directory: String,
}

impl<'r, 'a> AssetReadsBelow<'r, 'a> {
  pub(crate) fn new(reads: &'r AssetReads<'a>, directory: impl Into<String>) -> Self {
    Self {
      reads,
      directory: directory.into(),
    }
  }
}

impl FileSource for AssetReadsBelow<'_, '_> {
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>> {
    self.reads.read(&XrayLogicalPath::new(&format!(
      "{}\\{}",
      self.directory,
      format_portable_path(path)
    ))?)
  }

  fn describe(&self) -> String {
    format_path(&self.reads.get_root().join(&self.directory)).to_string()
  }
}
