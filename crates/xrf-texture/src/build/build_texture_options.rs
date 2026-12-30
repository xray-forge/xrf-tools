use std::path::PathBuf;

use xray_thm::ThmFile;
use xrf_dds::Quality;
use xrf_image::RgbaImage;

use crate::build::build_texture_normal_map::BuildTextureNormalMap;

/// Inputs of a texture build.
pub struct BuildTextureOptions {
  /// Path of the written texture, normally the `.dds` beside the descriptor; a bump's companion adds `#` to its name.
  pub destination: PathBuf,
  /// Pixels to encode; for a bump descriptor, the height in the colour and the gloss in the alpha.
  pub source: RgbaImage,
  /// Descriptor read as a recipe by [`crate::BuildTextureRecipe`].
  pub descriptor: ThmFile,
  /// External normal map a bump descriptor names, found by the caller; `None` for any other descriptor.
  pub normal_map: Option<BuildTextureNormalMap>,
  pub quality: Quality,
}
