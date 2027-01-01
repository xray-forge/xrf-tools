use crate::water::WaterShading;

/// Material of a water surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaterMaterial {
  /// Colour, with how little the water reflects in alpha.
  pub base_color_texture: Option<String>,
  /// Normals of the ripples, read twice and summed.
  pub normal_map_texture: Option<String>,
  pub foam_texture: Option<String>,
  /// Texture that the water bends what is behind it by.
  pub distortion_texture: Option<String>,
  /// Whether the water fades, darkens and foams by the depth under it, instead of hiding all that is behind it.
  pub is_soft: bool,
  pub shading: WaterShading,
}
