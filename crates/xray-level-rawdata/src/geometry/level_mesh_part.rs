use xray_object_rawdata::ObjectDecompile;

/// Object to merge into another, with the name its meshes take there.
pub(crate) struct LevelMeshPart {
  pub(crate) name: String,
  pub(crate) decompile: ObjectDecompile,
}
