use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::{ObjectCompileSource, ObjectCompiler, SkeletonGeometry};
use xrf_error::XrfResult;

/// Rigid skeleton of one breakable part, not yet encoded.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelBuildBreakablePart {
  /// Path in the level's directory, `meshes/brkbl#<n>.ogf`.
  pub(crate) path: String,
  pub(super) object: EditableObjectFile,
  pub(super) geometry: SkeletonGeometry,
}

impl LevelBuildBreakablePart {
  /// Encodes the part's OGF, with an empty description (`ogf_desc`'s defaults).
  ///
  /// # Errors
  ///
  /// Returns an error when the skeleton does not encode.
  pub(crate) fn write(&self) -> XrfResult<Vec<u8>> {
    ObjectCompiler::write_skeleton(
      &self.object,
      &self.geometry,
      &ObjectCompileSource {
        source_file: String::new(),
        convertor: String::new(),
        built_at: 0,
      },
    )
  }
}
