use xrf_math::{Vector2d, Vector3d};

/// Face of a part: its placed corners, their welded points, their placed normals, their texture coordinates, and the
/// index of its surface.
pub(crate) struct LevelBuildPartFace {
  pub(crate) corners: [Vector3d; 3],
  pub(crate) points: [u32; 3],
  pub(crate) normals: [Vector3d; 3],
  pub(crate) texture_coordinates: [Vector2d; 3],
  pub(crate) surface: usize,
}
