use xrf_math::glam::Vec3;

use crate::lighting::weather::render_thunderbolt_glow::RenderThunderboltGlow;

/// Bolt that strikes this frame, as `dxThunderboltRender` draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderThunderboltStrike {
  /// Name of the bolt in the thunder's bolts, which gives its model and its glows' textures.
  pub bolt: String,
  /// `current_xform` in renderer space: the directions of the model's axes, scaled by the bolt's length.
  pub axes: [Vec3; 3],
  /// Position of the bolt's top, in renderer space.
  pub position: Vec3,
  /// Downward shift of the model's texture coordinates, which flickers between its halves late in the strike.
  pub shift: f32,
  pub top: RenderThunderboltGlow,
  pub center: RenderThunderboltGlow,
}
