use crate::terrain::TerrainMaterialLayer;

/// Material of a ground: one texture over all of it, and four layers weighed by a mask.
#[derive(Clone, Debug, PartialEq)]
pub struct TerrainMaterial {
  /// Colour of the whole ground, with its baked light in alpha.
  pub base_color_texture: String,
  /// Weights of the four layers, one a channel, over the same coordinate as the base.
  pub mask_texture: String,
  pub layers: [TerrainMaterialLayer; 4],
  /// Repeats of every layer over one repeat of the base.
  pub layer_scale: f32,
  /// Lighting model, as [`crate::StandardMaterial::lighting_model`].
  pub lighting_model: f32,
}
