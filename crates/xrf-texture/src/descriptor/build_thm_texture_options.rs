use std::path::PathBuf;

use xray_thm::ThmFile;
use xrf_dds::Quality;
use xrf_image::RgbaImage;

use crate::descriptor::build_thm_texture_normal_map::BuildThmTextureNormalMap;

/// Inputs of a texture build from a descriptor.
pub struct BuildThmTextureOptions {
  /// Path of the written texture, normally the `.dds` beside the descriptor; a bump's companion adds `#` to its name.
  pub destination: PathBuf,
  /// Pixels to encode; for a bump descriptor, the height in the colour and the gloss in the alpha.
  pub source: RgbaImage,
  /// Descriptor read by [`crate::BuildThmTextureRecipe`].
  pub descriptor: ThmFile,
  /// External normal map a bump descriptor names, found by the caller; `None` for any other descriptor.
  pub normal_map: Option<BuildThmTextureNormalMap>,
  pub quality: Quality,
}
