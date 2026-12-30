use xrf_dds::{DdsMipChain, DdsMipFilter, DdsMipmaps};
use xrf_error::XrfResult;
use xrf_image::RgbaImage;

use crate::build::recipe::build_texture_advanced_chain::BuildTextureAdvancedChain;
use crate::build::recipe::build_texture_fade::BuildTextureFade;

/// Levels of a texture below its base, by the code that reduces them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildTextureMipmaps {
  /// Base level alone.
  Disabled,
  /// Chain the filter reduces from the base, faded as nvDXT fades it.
  Filtered {
    filter: DdsMipFilter,
    fade: BuildTextureFade,
  },
  /// Chain the SDK reduces itself for the `Advanced` filter.
  Advanced(BuildTextureAdvancedChain),
}

impl BuildTextureMipmaps {
  /// Builds the mip chain of one face.
  ///
  /// # Errors
  ///
  /// Returns an error when the face has no pixels, or the `Advanced` chain cannot halve one of its levels.
  pub fn build(&self, face: RgbaImage) -> XrfResult<DdsMipChain> {
    match self {
      Self::Disabled => DdsMipChain::build(face, DdsMipmaps::Disabled),
      Self::Filtered { filter, fade } => fade.fade_chain(DdsMipChain::build(face, DdsMipmaps::Filtered(*filter))?),
      Self::Advanced(chain) => chain.build(&face),
    }
  }
}
