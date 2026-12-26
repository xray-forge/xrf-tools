use xrf_math::glam::Vec4;

/// Run of a mesh's triangles that is culled as one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticMeshCluster {
  /// First index of the run, in the mesh's indices.
  pub first_index: u32,
  pub triangles: u32,
  /// Bounding sphere, as centre and radius.
  pub sphere: Vec4,
}
