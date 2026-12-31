use std::path::Path;

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_gltf::GltfFormat;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::clip::xray_motion_import::XrayMotionImport;
use crate::tree::model_source_file::ModelSourceFile;
use crate::xray_model_import::XrayModelImport;

/// Model or motion bank to import: its file, its place in the tree, and those of what is written.
pub(crate) struct SourceModel {
  pub(crate) file: ModelSourceFile,
  pub(crate) path: XrayLogicalPath,
  /// Place of the one file it becomes, unless it is a bank that is written in parts.
  pub(crate) whole: XrayLogicalPath,
  /// Places of the files it becomes, each glTF file before its definitions and its arrays.
  pub(crate) written: Vec<XrayLogicalPath>,
  /// Places that a model has in the other form of glTF, which this import leaves stale.
  pub(crate) other: Vec<XrayLogicalPath>,
  /// Names of the definitions of each glTF file.
  pub(crate) names: Vec<String>,
  /// Place of a model's rig, which not every model has or keeps to itself.
  pub(crate) rig: Option<XrayLogicalPath>,
  /// Place of a model's user data, which not every model has.
  pub(crate) user_data: Option<XrayLogicalPath>,
}

impl SourceModel {
  /// Creates the source of `file` to write in `format`. A motion bank is read through `search`, since its motions
  /// decide what it becomes.
  ///
  /// # Errors
  ///
  /// Returns an error when its place cannot be a path in a tree, or a motion bank does not read.
  pub(crate) fn open(search: &XraySearch, file: ModelSourceFile, format: GltfFormat) -> XrfResult<Self> {
    let path: XrayLogicalPath = XrayLogicalPath::new(file.get_place())?;
    let whole: XrayLogicalPath = XrayModelImport::name_gltf(&path, format)?;
    let is_bank: bool = path.has_extension(XrayExtension::Omf);
    let clips: Vec<XrayLogicalPath> = if is_bank {
      XrayMotionImport::list_files(file.read(search)?, &path, format)?
    } else {
      vec![whole.clone()]
    };
    let names: Vec<String> = clips.iter().map(XrayModelImport::get_definition_name).collect();
    let mut written: Vec<XrayLogicalPath> = Vec::with_capacity(clips.len() * 3);

    for gltf in clips {
      let definitions: XrayLogicalPath = XrayModelImport::name_definitions(&gltf)?;
      let buffer: Option<XrayLogicalPath> = Self::name_buffer(&gltf, format)?;

      written.extend([gltf, definitions]);
      written.extend(buffer);
    }

    let mut other: Vec<XrayLogicalPath> = Vec::new();

    if !is_bank {
      let gltf: XrayLogicalPath = XrayModelImport::name_gltf(&path, format.get_other())?;

      other.extend(Self::name_buffer(&gltf, format.get_other())?);
      other.push(gltf);
    }

    Ok(Self {
      file,
      rig: (!is_bank).then(|| XrayModelImport::name_rig(&whole)).transpose()?,
      user_data: (!is_bank)
        .then(|| XrayModelImport::name_user_data(&whole))
        .transpose()?,
      path,
      whole,
      written,
      other,
      names,
    })
  }

  /// Returns the place of the arrays of a glTF file, or `None` when they are in it.
  fn name_buffer(gltf: &XrayLogicalPath, format: GltfFormat) -> XrfResult<Option<XrayLogicalPath>> {
    (format == GltfFormat::Text)
      .then(|| {
        XrayLogicalPath::new(
          &Path::new(gltf.as_str())
            .with_extension(GltfFormat::BUFFER_EXTENSION)
            .to_string_lossy(),
        )
      })
      .transpose()
  }

  /// Returns whether this is a motion bank.
  pub(crate) fn is_bank(&self) -> bool {
    self.path.has_extension(XrayExtension::Omf)
  }

  /// Writes a place in a tree as reports name it.
  pub(crate) fn format_place(path: &XrayLogicalPath) -> String {
    path.as_str().replace('\\', "/")
  }
}
