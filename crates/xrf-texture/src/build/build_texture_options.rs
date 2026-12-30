use std::path::PathBuf;

use xrf_dds::Quality;
use xrf_image::RgbaImage;

use crate::build::recipe::build_texture_recipe::BuildTextureRecipe;

/// Inputs of a texture build.
pub struct BuildTextureOptions {
  /// Path of the written texture; a bump pair's companion adds `#` to its name.
  pub destination: PathBuf,
  /// Pixels to encode; for a bump pair, the height in the colour and the gloss in the alpha.
  pub source: RgbaImage,
  pub recipe: BuildTextureRecipe,
  /// Normals that replace a bump pair's derived ones, of the source's size; `None` for a single texture.
  pub normal_map: Option<RgbaImage>,
  pub quality: Quality,
}
