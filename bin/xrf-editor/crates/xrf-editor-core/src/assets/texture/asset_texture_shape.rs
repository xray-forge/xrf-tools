use serde::Serialize;
use xrf_dds::{DdsFile, DdsMetadata};

/// Pixel layout a DDS header declares.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetTextureShape {
  pub width: u32,
  pub height: u32,
  /// Number of mipmap levels, one meaning no mip chain.
  pub mipmap_levels: u32,
  /// Format name from [`DdsMetadata::get_format_label`].
  pub format: String,
}

impl AssetTextureShape {
  /// Reads the shape from a DDS file in memory, or returns `None` when its header is not readable.
  pub fn of_bytes(bytes: &[u8]) -> Option<Self> {
    DdsFile::read_metadata_from_bytes(bytes).ok().as_ref().map(Self::from)
  }
}

impl From<&DdsMetadata> for AssetTextureShape {
  fn from(metadata: &DdsMetadata) -> Self {
    Self {
      width: metadata.width,
      height: metadata.height,
      mipmap_levels: metadata.mipmap_levels,
      format: metadata.get_format_label(),
    }
  }
}
