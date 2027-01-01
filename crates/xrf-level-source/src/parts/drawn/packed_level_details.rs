use xrf_visual::DetailsPackage;

use crate::parts::LevelTextureReference;

/// Packed level grass, with the alpha cutoff of each model and the textures they name.
pub struct PackedLevelDetails {
  pub package: DetailsPackage,
  pub cutoffs: Vec<f32>,
  pub textures: Vec<LevelTextureReference>,
}
