use crate::material_blend::MaterialBlend;

/// Material of a particle effect's sprite.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleMaterial {
  /// How its colour is laid over the scene, or `None` for a sprite that only distorts what is behind it.
  pub blend: Option<MaterialBlend>,
  pub base_color_texture: Option<String>,
  /// Texture that the sprite bends what is behind it by.
  pub distortion_texture: Option<String>,
  /// Whether its textures end at their edge instead of repeating.
  pub is_clamped: bool,
}
