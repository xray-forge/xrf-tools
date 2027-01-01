use xrf_material::MaterialBlend;

/// Picture of a bolt's glow, which always faces the view.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLightningGlowMaterial {
  pub texture: String,
  /// How it is laid over the scene; its cutoff is not read.
  pub blend: MaterialBlend,
}
