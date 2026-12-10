use xrf_math::glam::Vec4;

/// A run of a mesh's triangles culled as one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticMeshCluster {
  /// Its first index, counted in the mesh's indices.
  pub first_index: u32,
  pub triangles: u32,
  /// The sphere holding it: its centre, then its radius.
  pub sphere: Vec4,
}
