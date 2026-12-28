use xray_thm::{ThmFile, ThmFormat, ThmTextureFlag, ThmTextureParamChunk, ThmTextureType};
use xrf_dds::{DdsEncoding, ImageFormat, Quality};
use xrf_error::{XrfError, XrfResult};

use crate::build::recipe::build_texture_bump_pair::BuildTextureBumpPair;
use crate::build::recipe::build_texture_fade::BuildTextureFade;
use crate::build::recipe::build_texture_layout::BuildTextureLayout;
use crate::build::recipe::build_texture_mipmaps::BuildTextureMipmaps;
use crate::build::recipe::build_texture_omission::BuildTextureOmission;

/// Build settings read from a descriptor, as the SDK's `DXTCompress` reads them (`xray/trunk/xrDXT/DXT.cpp`).
#[derive(Clone, Debug, PartialEq)]
pub struct BuildTextureRecipe {
  pub layout: BuildTextureLayout,
  /// Encoded format, from the descriptor's own.
  pub format: ImageFormat,
  /// Whether BC1 cuts out the transparent texels, `tfADXT1`; `tfDXT1` writes every block opaque.
  pub is_cut_out: bool,
  pub mipmaps: BuildTextureMipmaps,
  /// Recipe fields this build does not apply, in the order the descriptor declares them.
  pub omissions: Vec<BuildTextureOmission>,
}

impl BuildTextureRecipe {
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
      ThmTextureType::BumpMap => {
        return Ok(Self {
          layout: BuildTextureLayout::BumpPair(BuildTextureBumpPair::of(file)),
          format: BuildTextureBumpPair::FORMAT.to_candidate().to_image_format(),
          is_cut_out: false,
          mipmaps: BuildTextureMipmaps::Filtered {
            filter: BuildTextureBumpPair::MIP_FILTER,
            fade: BuildTextureFade::NONE,
          },
          omissions: Vec::new(),
        });
      }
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
      layout,
      format: Self::resolve_image_format(param.format)?,
      is_cut_out: param.format == ThmFormat::Dxt1Alpha,
      mipmaps: BuildTextureMipmaps::of(param, file.fade_delay),
      omissions: Self::list_omissions(param),
    })
  }

  /// Returns the encoding at `quality`, with BC1's cut-out where the descriptor asks for it.
  pub fn get_encoding(&self, quality: Quality) -> DdsEncoding {
    let encoding: DdsEncoding = DdsEncoding::new(self.format, quality);

    if self.is_cut_out {
      encoding.with_cut_out()
    } else {
      encoding
    }
  }

  /// Returns the encoded format for a descriptor's, for the five this build can write.
  fn resolve_image_format(format: ThmFormat) -> XrfResult<ImageFormat> {
    match format {
      // `tfDXT1` discards the source's alpha; `tfADXT1` keeps one bit, which the recipe's cut-out writes.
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

  /// Lists every recipe field the descriptor sets that this build does not apply.
  ///
  /// Dithering is not listed: nvDXT dithers only conversions to 16 bits, none of which are written here, and its header
  /// says even that is disabled (`xray/trunk/xrDXT/nvdxt_options.h`). Fades are applied to every chain.
  fn list_omissions(param: &ThmTextureParamChunk) -> Vec<BuildTextureOmission> {
    [
      (ThmTextureFlag::BinaryAlpha, BuildTextureOmission::BinaryAlpha),
      (ThmTextureFlag::AlphaBorder, BuildTextureOmission::AlphaBorder),
      (ThmTextureFlag::ColorBorder, BuildTextureOmission::ColorBorder),
    ]
    .into_iter()
    .filter(|(flag, _)| param.flags.has(*flag))
    .map(|(_, omission)| omission)
    .collect()
  }
}
