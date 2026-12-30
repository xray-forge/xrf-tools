use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_model_xray_import::XrayModelImport;
use xrf_vfs::XrayLogicalPath;

/// Model to import: its file, its place in the tree, and that of what is written.
pub(crate) struct SourceModel {
  pub(crate) file: PathBuf,
  pub(crate) path: XrayLogicalPath,
  pub(crate) written: XrayLogicalPath,
}

impl SourceModel {
  /// Creates the model of `file` at `place`, a path below the root of its tree.
  ///
  /// # Errors
  ///
  /// Returns an error when `place` cannot be a path in a tree.
  pub(crate) fn new(file: PathBuf, place: &str) -> XrfResult<Self> {
    let path: XrayLogicalPath = XrayLogicalPath::new(place)?;

    Ok(Self {
      file,
      written: XrayModelImport::name_glb(&path)?,
      path,
    })
  }
}
