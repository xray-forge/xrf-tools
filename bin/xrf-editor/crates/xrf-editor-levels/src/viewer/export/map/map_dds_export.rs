use serde::Deserialize;
use xrf_dds::{DdsEncoding, DdsMipFilter, DdsMipmaps};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

/// DDS settings of a level map's export: its format, encoding quality and mipmaps.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapDdsExport {
  pub format: TextureEncodingFormat,
  pub quality: TextureEncodingQuality,
  /// Whether the DDS has its whole mip chain, reduced with the X-Ray converter's Kaiser kernel.
  pub is_mipmapped: bool,
}

impl MapDdsExport {
  /// Returns the encoder for these settings.
  pub(crate) fn to_encoding(self) -> DdsEncoding {
    DdsEncoding::new(self.format.to_candidate().to_image_format(), self.quality.to_quality())
  }

  /// Returns the mipmaps: the whole chain, reduced with the X-Ray converter's Kaiser kernel, or none.
  pub(crate) fn to_mipmaps(self) -> DdsMipmaps {
    if self.is_mipmapped {
      DdsMipmaps::Filtered(DdsMipFilter::Kaiser)
    } else {
      DdsMipmaps::Disabled
    }
  }
}
