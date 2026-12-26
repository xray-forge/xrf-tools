use xrf_math::Matrix4x4;

/// Placement of a model's impostor: the visual index of its first placement's `MT_LOD`, and that placement.
pub(crate) struct LevelTreeImpostorFrame {
  pub(crate) reference: String,
  pub(crate) lod: u32,
  pub(crate) placement: Matrix4x4,
}
