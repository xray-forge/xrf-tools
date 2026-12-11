use std::path::{Path, PathBuf};

use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_fs::HostRelativePath;
use xrf_object_rawdata::ObjectProvenance;

/// One object a decompiled scene places, written under the objects root (`$objects$`) with its own sidecar.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelSceneObjectFile {
  /// Its path under the objects root without the extension, as the scene object's `reference_name` names it.
  pub reference: String,
  pub object: EditableObjectFile,
  pub provenance: ObjectProvenance,
}

impl LevelSceneObjectFile {
  /// The extension the reference leaves off.
  pub const EXTENSION: &'static str = "object";

  /// Its path under `objects_root`, the reference's `\` parts as directories.
  ///
  /// # Errors
  ///
  /// As [`Self::get_reference_path`].
  pub fn get_path(&self, objects_root: &Path) -> XrfResult<PathBuf> {
    Self::get_reference_path(objects_root, &self.reference)
  }

  /// The path under `objects_root` of the object `reference` names, as the Level Editor resolves `$objects$`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the reference, taken from a scene or a library, names no file below the root: one
  /// climbing out of it with `..`, carrying a drive, holding a name Windows reserves, or empty.
  pub fn get_reference_path(objects_root: &Path, reference: &str) -> XrfResult<PathBuf> {
    Ok(objects_root.join(Self::get_relative_path(reference)?))
  }

  /// The path below the objects root of the object `reference` names.
  ///
  /// # Errors
  ///
  /// As [`Self::get_reference_path`].
  pub fn get_relative_path(reference: &str) -> XrfResult<HostRelativePath> {
    Ok(HostRelativePath::new_file(reference, "Object reference")?.with_extension(Self::EXTENSION))
  }
}
