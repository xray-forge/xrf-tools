/// Sun sprite that a lens flare draws in the sky (`CLensFlareDescriptor::m_Source`).
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSunSprite {
  /// Texture reference.
  pub texture: String,
  /// Half its side, as a share of the distance it is drawn at.
  pub radius: f32,
  /// `sun_ignore_color`: whether it is drawn white rather than in the sun's colour.
  pub is_colorless: bool,
}
