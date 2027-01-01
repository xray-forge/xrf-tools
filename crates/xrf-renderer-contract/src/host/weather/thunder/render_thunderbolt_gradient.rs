use xrf_material::MaterialBlend;

/// Glow at a bolt's top or middle that always faces the view.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderThunderboltGradient {
  /// Opacity, multiplied by the strike's phase.
  pub opacity: f32,
  /// Width and height as shares of the bolt's length, each a radius.
  pub radius: [f32; 2],
  pub texture: String,
  /// How it is laid over the scene; its cutoff is not read.
  pub blend: MaterialBlend,
}
