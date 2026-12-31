use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_gltf::{GltfFile, GltfFormat};
use xrf_model_definition::MaterialRemap;
use xrf_vfs::{XrayLogicalPath, XraySearch};

/// glTF file that a visual is drawn from, and how the visual differs from it.
pub(crate) struct AuthoredFile {
  /// Path as a definition writes it, or that of the file found by the visual's own name.
  pub(crate) path: String,
  /// Materials drawn in place of those in the file.
  pub(crate) material_remaps: Vec<MaterialRemap>,
}

impl AuthoredFile {
  /// Reads the file, whose arrays may be in one beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when it is no glTF file, or it or the arrays cannot be read.
  pub(crate) fn read(&self, search: &XraySearch) -> XrfResult<GltfFile> {
    let path: XrayLogicalPath = XrayLogicalPath::new(&self.path)?;

    if GltfFormat::find_by_path(Path::new(path.as_str())).is_none() {
      return Err(XrfError::invalid(format!("its source {} is no glTF file", self.path)));
    }

    GltfFile::read(&search.read(path.as_str())?, |name| {
      let directory: XrayLogicalPath = path
        .parent()
        .ok_or_else(|| XrfError::invalid("the file is in no directory"))?;

      search.read(directory.join(name)?.as_str())
    })
  }
}
