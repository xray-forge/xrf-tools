use xray_thm::{ThmMipFilter, ThmTextureFlag, ThmTextureParamChunk};
use xrf_dds::{DdsMipChain, DdsMipFilter, DdsMipmaps};
use xrf_error::XrfResult;
use xrf_image::RgbaImage;

use crate::build::recipe::build_texture_advanced_chain::BuildTextureAdvancedChain;
use crate::build::recipe::build_texture_fade::BuildTextureFade;

/// Levels of a texture below its base, by the code that reduces them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildTextureMipmaps {
  /// Base level alone, for a descriptor without `flGenerateMipMaps`.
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
  /// Reads the levels `param` asks for, fading from the level `fade_delay` names.
  pub fn of(param: &ThmTextureParamChunk, fade_delay: Option<u8>) -> Self {
    if !param.flags.has(ThmTextureFlag::GenerateMipMaps) {
      return Self::Disabled;
    }

    let fade: BuildTextureFade = BuildTextureFade::of(param, fade_delay);
    let filter: DdsMipFilter = match param.mip_filter {
      // Not a filter: `DXTCompressImage` reduces this chain itself and passes the levels to nvDXT.
      ThmMipFilter::Advanced => {
        return Self::Advanced(BuildTextureAdvancedChain { fade });
      }
      ThmMipFilter::Box => DdsMipFilter::Box,
      ThmMipFilter::Point => DdsMipFilter::Point,
      ThmMipFilter::Triangle => DdsMipFilter::Triangle,
      ThmMipFilter::Quadratic => DdsMipFilter::Quadratic,
      ThmMipFilter::Cubic => DdsMipFilter::Cubic,
      ThmMipFilter::Catrom => DdsMipFilter::Catrom,
      ThmMipFilter::Mitchell => DdsMipFilter::Mitchell,
      ThmMipFilter::Gaussian => DdsMipFilter::Gaussian,
      ThmMipFilter::Sinc => DdsMipFilter::Sinc,
      ThmMipFilter::Bessel => DdsMipFilter::Bessel,
      ThmMipFilter::Hanning => DdsMipFilter::Hanning,
      ThmMipFilter::Hamming => DdsMipFilter::Hamming,
      ThmMipFilter::Blackman => DdsMipFilter::Blackman,
      ThmMipFilter::Kaiser => DdsMipFilter::Kaiser,
      // The SDK's `switch` has no case for an unnamed filter, so nvDXT kept its own default; box is the closest one
      // here.
      ThmMipFilter::Unknown(_) => DdsMipFilter::Box,
    };

    Self::Filtered { filter, fade }
  }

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
