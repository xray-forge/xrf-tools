use xrf_object_rawdata::ObjectDecompile;

/// An object whose meshes join another's under one name ([`LevelMeshMerge::merge`]).
///
/// [`LevelMeshMerge::merge`]: crate::geometry::level_mesh_merge::LevelMeshMerge::merge
pub(crate) struct LevelMeshPart {
  pub(crate) name: String,
  pub(crate) decompile: ObjectDecompile,
}
