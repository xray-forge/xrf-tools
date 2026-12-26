use xrf_material::XraySurfaceDraw;

/// Glow at a bolt's top or middle that always faces the view (`SThunderboltDesc::SFlare`).
#[derive(Clone, Debug, PartialEq)]
pub struct RenderThunderboltGradient {
  /// Opacity, multiplied by the strike's phase.
  pub opacity: f32,
  /// Width and height as shares of the bolt's length, each a radius.
  pub radius: [f32; 2],
  pub texture: String,
  /// Compositing of its shader.
  pub draw: XraySurfaceDraw,
}
