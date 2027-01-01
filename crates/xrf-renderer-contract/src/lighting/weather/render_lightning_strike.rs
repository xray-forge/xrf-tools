use xrf_math::glam::Vec3;

use crate::lighting::weather::render_lightning_glow::RenderLightningGlow;

/// Lightning that strikes this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLightningStrike {
  /// Index of the bolt in [`crate::RenderLightningAssets::bolts`].
  pub bolt: usize,
  /// Directions of the model's axes in renderer space, scaled by the bolt's length.
  pub axes: [Vec3; 3],
  /// Position of the bolt's top, in renderer space.
  pub position: Vec3,
  /// Downward shift of the model's texture coordinates, which flickers between its halves late in the strike.
  pub shift: f32,
  pub top: RenderLightningGlow,
  pub center: RenderLightningGlow,
}
