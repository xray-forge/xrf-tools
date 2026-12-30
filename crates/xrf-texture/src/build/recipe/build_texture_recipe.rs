use std::path::{Path, PathBuf};

use crate::build::recipe::build_texture_bump_pair::BuildTextureBumpPair;
use crate::build::recipe::build_texture_settings::BuildTextureSettings;
use crate::bump::GenerateBumpProcessor;

/// Settings of a build, for one texture or a bump pair.
#[derive(Clone, Debug, PartialEq)]
pub enum BuildTextureRecipe {
  /// One texture.
  Texture(BuildTextureSettings),
  /// `<name>.dds` and `<name>#.dds` pair, from one source with the height in its colour and the gloss in its alpha, as
  /// the SDK's `DXTCompressBump` reads it.
  BumpPair(BuildTextureBumpPair),
}

impl BuildTextureRecipe {
  /// Returns every file a build of this recipe writes for `destination`: the texture, and a bump pair's `#` companion.
  pub fn get_written_paths(&self, destination: &Path) -> Vec<PathBuf> {
    match self {
      Self::Texture(_) => vec![destination.to_path_buf()],
      Self::BumpPair(_) => GenerateBumpProcessor::pair_paths(&BuildTextureBumpPair::bump_of(destination)).to_vec(),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_dds::{DdsMipFilter, ImageFormat};

  use super::BuildTextureRecipe;
  use crate::build::recipe::build_texture_bump_pair::BuildTextureBumpPair;
  use crate::build::recipe::build_texture_layout::BuildTextureLayout;
  use crate::build::recipe::build_texture_mipmaps::BuildTextureMipmaps;
  use crate::build::recipe::build_texture_settings::BuildTextureSettings;
  use crate::bump::GenerateBumpFormat;

  #[test]
  fn names_every_file_a_build_writes() {
    let pair: BuildTextureRecipe = BuildTextureRecipe::BumpPair(BuildTextureBumpPair {
      virtual_height: 0.05,
      mip_filter: DdsMipFilter::Box,
      format: GenerateBumpFormat::Bc3,
    });
    let cube: BuildTextureRecipe = BuildTextureRecipe::Texture(BuildTextureSettings {
      layout: BuildTextureLayout::CubeStrip,
      format: ImageFormat::Rgba8Unorm,
      is_cut_out: false,
      mipmaps: BuildTextureMipmaps::Disabled,
    });

    assert_eq!(
      pair.get_written_paths(Path::new("stone_bump.dds")),
      [PathBuf::from("stone_bump.dds"), PathBuf::from("stone_bump#.dds")]
    );
    assert_eq!(cube.get_written_paths(Path::new("sky.dds")), [PathBuf::from("sky.dds")]);
  }
}
