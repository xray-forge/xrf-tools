use xrf_math::Matrix4x4;

use crate::light::vertex::light_tree_color::LightTreeColor;

/// Placement of a multi-use model's visual, an `MT_TREE` visual (`OGF_Reference`), drawn by the reference's transform
/// and lit through its scale and bias.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryTree {
  /// Index into `build.prj`'s multi-use models.
  pub model: u32,
  /// Index of the visual within the model.
  pub visual: u32,
  /// Index into `build.prj`'s multi-use references.
  pub reference: u32,
  pub sector: u16,
  pub transform: Matrix4x4,
  /// Scale of the vertices' light, `c_scale`.
  pub scale: LightTreeColor,
  /// Bias of the vertices' light, `c_bias`.
  pub bias: LightTreeColor,
}
