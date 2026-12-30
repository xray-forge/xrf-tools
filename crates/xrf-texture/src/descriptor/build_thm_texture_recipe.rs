use xray_thm::{ThmBumpChunk, ThmFile, ThmFormat, ThmMipFilter, ThmTextureFlag, ThmTextureParamChunk, ThmTextureType};
use xrf_dds::{DdsMipFilter, ImageFormat};
use xrf_error::{XrfError, XrfResult};

use crate::build::{
  BuildTextureAdvancedChain, BuildTextureBumpPair, BuildTextureFade, BuildTextureLayout, BuildTextureMipmaps,
  BuildTextureRecipe, BuildTextureSettings,
};
use crate::bump::GenerateBumpFormat;
use crate::descriptor::build_thm_texture_omission::BuildThmTextureOmission;

/// Build recipe read from a descriptor, as the SDK's `DXTCompress` reads it (`xray/trunk/xrDXT/DXT.cpp`).
#[derive(Clone, Debug, PartialEq)]
pub struct BuildThmTextureRecipe {
  pub recipe: BuildTextureRecipe,
  /// Texture whose normals replace a bump's derived ones, `ext_normal_map_name`, when a bump descriptor names one.
  pub normal_map_name: Option<String>,
  /// Fields this build does not apply, in the order the descriptor declares them.
  pub omissions: Vec<BuildThmTextureOmission>,
}

impl BuildThmTextureRecipe {
  /// Format of both halves of a bump pair, `fmt0.fmt` in `DXTCompressBump`, whatever the descriptor's own.
  ///
  /// A descriptor cannot name BC7, so rebuilding a pair generated as BC7 returns it to this format.
  const BUMP_FORMAT: GenerateBumpFormat = GenerateBumpFormat::Bc3;

  /// Kernel both halves of a bump pair are reduced with, `fmt0`'s default, whatever the descriptor's own filter.
  const BUMP_MIP_FILTER: DdsMipFilter = DdsMipFilter::Box;

  /// Reads a descriptor as a build recipe.
  ///
  /// A bump descriptor's format and mip settings are ignored, as in `DXTCompressBump`, so it omits nothing. An
  /// unsupported format is refused rather than replaced, since the result would load but not be the texture described.
  ///
  /// # Errors
  ///
  /// Returns an error for a texture type the SDK does not name, and, unless it is a bump descriptor, when it has no
  /// texture parameters or names a format this build cannot write.
  pub fn of(file: &ThmFile) -> XrfResult<Self> {
    // `STextureParams` starts zeroed, which is `ttImage`, so a descriptor without a type chunk is an image.
    let layout: BuildTextureLayout = match file.texture_type.unwrap_or_default() {
      ThmTextureType::Image | ThmTextureType::NormalMap | ThmTextureType::Terrain => BuildTextureLayout::Planar,
      ThmTextureType::CubeMap => BuildTextureLayout::CubeStrip,
      ThmTextureType::BumpMap => return Ok(Self::of_bump(file)),
      ThmTextureType::Unknown(raw) => {
        return Err(XrfError::invalid(format!(
          "Cannot build a texture of type {raw}, which the SDK has no name for and refuses"
        )));
      }
    };
    let param: &ThmTextureParamChunk = file
      .texture_param
      .as_ref()
      .ok_or_else(|| XrfError::invalid("Cannot build from a descriptor carrying no texture parameters"))?;

    Ok(Self {
      recipe: BuildTextureRecipe::Texture(BuildTextureSettings {
        layout,
        format: Self::resolve_image_format(param.format)?,
        is_cut_out: param.format == ThmFormat::Dxt1Alpha,
        mipmaps: Self::read_mipmaps(param, file.fade_delay),
      }),
      normal_map_name: None,
      omissions: Self::list_omissions(param),
    })
  }

  /// Reads the settings `DXTCompressBump` takes from a bump descriptor.
  fn of_bump(file: &ThmFile) -> Self {
    Self {
      recipe: BuildTextureRecipe::BumpPair(BuildTextureBumpPair {
        virtual_height: file
          .bump
          .as_ref()
          .map_or(ThmBumpChunk::DEFAULT_VIRTUAL_HEIGHT, |bump| bump.virtual_height),
        mip_filter: Self::BUMP_MIP_FILTER,
        format: Self::BUMP_FORMAT,
      }),
      normal_map_name: file.ext_normal_map_name.clone().filter(|name| !name.is_empty()),
      omissions: Vec::new(),
    }
  }

  /// Returns the encoded format for a descriptor's, for the five this build can write.
  fn resolve_image_format(format: ThmFormat) -> XrfResult<ImageFormat> {
    match format {
      // `tfDXT1` discards the source's alpha; `tfADXT1` keeps one bit, which the settings' cut-out writes.
      ThmFormat::Dxt1 | ThmFormat::Dxt1Alpha => Ok(ImageFormat::BC1RgbaUnorm),
      ThmFormat::Dxt3 => Ok(ImageFormat::BC2RgbaUnorm),
      ThmFormat::Dxt5 => Ok(ImageFormat::BC3RgbaUnorm),
      ThmFormat::Rgba => Ok(ImageFormat::Rgba8Unorm),
      other => Err(XrfError::invalid(format!(
        "Cannot build a texture in format '{}', which this build has no encoder for",
        other.label()
      ))),
    }
  }

  /// Reads the levels `param` asks for, fading from the level `fade_delay` names.
  fn read_mipmaps(param: &ThmTextureParamChunk, fade_delay: Option<u8>) -> BuildTextureMipmaps {
    if !param.flags.has(ThmTextureFlag::GenerateMipMaps) {
      return BuildTextureMipmaps::Disabled;
    }

    let fade: BuildTextureFade = Self::read_fade(param, fade_delay);
    let filter: DdsMipFilter = match param.mip_filter {
      // Not a filter: `DXTCompressImage` reduces this chain itself and passes the levels to nvDXT.
      ThmMipFilter::Advanced => {
        return BuildTextureMipmaps::Advanced(BuildTextureAdvancedChain { fade });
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

    BuildTextureMipmaps::Filtered { filter, fade }
  }

  /// Reads the fade of a descriptor from its texture parameters and the separate delay chunk.
  fn read_fade(param: &ThmTextureParamChunk, fade_delay: Option<u8>) -> BuildTextureFade {
    BuildTextureFade {
      fade_color: param.fade_color,
      fade_amount: param.fade_amount,
      // `STextureParams` starts zeroed, so a descriptor without the chunk fades from the first level.
      fade_delay: fade_delay.unwrap_or(0),
      is_fading_color: param.flags.has(ThmTextureFlag::FadeToColor),
      is_fading_alpha: param.flags.has(ThmTextureFlag::FadeToAlpha),
    }
  }

  /// Lists every field the descriptor sets that this build does not apply.
  ///
  /// Dithering is not listed: nvDXT dithers only conversions to 16 bits, none of which are written here, and its header
  /// says even that is disabled (`xray/trunk/xrDXT/nvdxt_options.h`). Fades are applied to every chain.
  fn list_omissions(param: &ThmTextureParamChunk) -> Vec<BuildThmTextureOmission> {
    [
      (ThmTextureFlag::BinaryAlpha, BuildThmTextureOmission::BinaryAlpha),
      (ThmTextureFlag::AlphaBorder, BuildThmTextureOmission::AlphaBorder),
      (ThmTextureFlag::ColorBorder, BuildThmTextureOmission::ColorBorder),
    ]
    .into_iter()
    .filter(|(flag, _)| param.flags.has(*flag))
    .map(|(_, omission)| omission)
    .collect()
  }
}
