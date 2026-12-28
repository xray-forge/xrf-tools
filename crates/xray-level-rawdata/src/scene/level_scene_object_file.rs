use std::path::{Path, PathBuf};

use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::ObjectProvenance;
use xrf_error::XrfResult;
use xrf_fs::HostRelativePath;

/// Object of a decompiled scene, written under the objects root (`$objects$`) with a sidecar.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelSceneObjectFile {
  /// Path under the objects root without the extension, as a scene object's `reference_name` has it.
  pub reference: String,
  pub object: EditableObjectFile,
  pub provenance: ObjectProvenance,
}

impl LevelSceneObjectFile {
  /// Extension the reference leaves off.
  pub const EXTENSION: &'static str = "object";

  /// Returns the object's path under `objects_root`.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::get_reference_path`].
  pub fn get_path(&self, objects_root: &Path) -> XrfResult<PathBuf> {
    Self::get_reference_path(objects_root, &self.reference)
  }

  /// Returns the path of the object `reference` under `objects_root`, as the Level Editor resolves `$objects$`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the reference is empty, climbs out of the root with `..`, has a drive, or holds a
  /// name Windows reserves.
  pub fn get_reference_path(objects_root: &Path, reference: &str) -> XrfResult<PathBuf> {
    Ok(objects_root.join(Self::get_relative_path(reference)?))
  }

  /// Returns the path of the object `reference` relative to the objects root.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::get_reference_path`].
  pub fn get_relative_path(reference: &str) -> XrfResult<HostRelativePath> {
    Ok(HostRelativePath::new_file(reference, "Object reference")?.with_extension(Self::EXTENSION))
  }
}
