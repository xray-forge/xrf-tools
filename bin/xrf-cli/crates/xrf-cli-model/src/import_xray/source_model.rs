use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_model_xray_import::{XrayModelImport, XrayMotionImport};
use xrf_vfs::XrayLogicalPath;

/// Model or motion bank to import: its file, its place in the tree, and those of what is written.
pub(crate) struct SourceModel {
  pub(crate) file: PathBuf,
  pub(crate) path: XrayLogicalPath,
  /// Place of the one file it becomes, unless it is a bank that is written in parts.
  pub(crate) whole: XrayLogicalPath,
  /// Places of the files it becomes.
  pub(crate) written: Vec<XrayLogicalPath>,
}

impl SourceModel {
  /// Creates the source of `file` at `place`, a path below the root of its tree. A motion bank is read, since its
  /// motions decide what it becomes.
  ///
  /// # Errors
  ///
  /// Returns an error when `place` cannot be a path in a tree, or a motion bank does not read.
  pub(crate) fn open(file: PathBuf, place: &str) -> XrfResult<Self> {
    let path: XrayLogicalPath = XrayLogicalPath::new(place)?;
    let whole: XrayLogicalPath = XrayModelImport::name_glb(&path)?;
    let written: Vec<XrayLogicalPath> = if XrayExtension::Omf.matches_path(&file) {
      XrayMotionImport::list_files(xrf_fs::read_file(&file, "Motion bank was not read")?, &path)?
    } else {
      vec![whole.clone()]
    };

    Ok(Self {
      file,
      path,
      whole,
      written,
    })
  }

  /// Returns whether this is a motion bank.
  pub(crate) fn is_bank(&self) -> bool {
    XrayExtension::Omf.matches_path(&self.file)
  }

  /// Writes a place in a tree as reports name it.
  pub(crate) fn format_place(path: &XrayLogicalPath) -> String {
    path.as_str().replace('\\', "/")
  }
}
