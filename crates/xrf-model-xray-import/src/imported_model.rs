use xrf_vfs::{XrayAsset, XrayLogicalPath};

/// A model written as glTF, and the textures it names.
#[derive(Debug)]
pub struct ImportedModel {
  /// Place of the `.glb` in the tree it is written to.
  pub path: XrayLogicalPath,
  /// Content of the `.glb`.
  pub bytes: Vec<u8>,
  /// Textures the file names, which belong in the same tree at their own logical paths.
  pub textures: Vec<XrayAsset>,
  /// References of the textures that were not found, in lower case.
  pub missing_textures: Vec<String>,
  pub vertices: usize,
  pub triangles: usize,
  /// Vertices of the source whose texture coordinates were not numbers, and are now zero.
  pub repaired_vertices: usize,
  /// Hit shapes of its bones.
  pub shapes: usize,
  /// Bones whose hit shape was left out, being of no kind the engine knows or describing no shape.
  pub skipped_shapes: Vec<String>,
}
