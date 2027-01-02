/// Sun sprite that a lens flare draws in the sky.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSunSprite {
  /// Texture reference.
  pub texture: String,
  /// Half its side, as a share of the distance it is drawn at.
  pub radius: f32,
  /// Whether it is drawn white rather than in the sun's colour.
  pub is_colorless: bool,
}
