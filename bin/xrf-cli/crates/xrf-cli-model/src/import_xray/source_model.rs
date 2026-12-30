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
  /// Places of the files it becomes, each `.glb` before its definitions.
  pub(crate) written: Vec<XrayLogicalPath>,
  /// Names of the definitions of each `.glb`.
  pub(crate) names: Vec<String>,
  /// Place of a model's user data, which not every model has.
  pub(crate) user_data: Option<XrayLogicalPath>,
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
    let is_bank: bool = XrayExtension::Omf.matches_path(&file);
    let clips: Vec<XrayLogicalPath> = if is_bank {
      XrayMotionImport::list_files(xrf_fs::read_file(&file, "Motion bank was not read")?, &path)?
    } else {
      vec![whole.clone()]
    };
    let names: Vec<String> = clips.iter().map(XrayModelImport::get_definition_name).collect();
    let mut written: Vec<XrayLogicalPath> = Vec::with_capacity(clips.len() * 2);

    for glb in clips {
      let definitions: XrayLogicalPath = XrayModelImport::name_definitions(&glb)?;

      written.extend([glb, definitions]);
    }

    Ok(Self {
      file,
      user_data: (!is_bank)
        .then(|| XrayModelImport::name_user_data(&whole))
        .transpose()?,
      path,
      whole,
      written,
      names,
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
