use crate::host::weather::lightning::render_lightning_glow_material::RenderLightningGlowMaterial;

/// Bolt of lightning: a model and two glows.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLightningBolt {
  /// Index of its model in [`crate::RenderLightningAssets::models`], or `None` for a bolt of glows alone.
  pub model: Option<usize>,
  /// Glow at the bolt's top.
  pub top: RenderLightningGlowMaterial,
  /// Glow at the bolt's middle.
  pub center: RenderLightningGlowMaterial,
}
