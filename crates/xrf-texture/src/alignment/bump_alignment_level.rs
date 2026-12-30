use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::XrfResult;
use xrf_image::RgbaImage;

use crate::alignment::BumpAlignment;

/// Decoded texture of a pair for [`BumpAlignment::compare`], at its largest level within
/// [`BumpAlignment::MEASURED_SIDE`].
pub struct BumpAlignmentLevel {
  /// Size in texels of the texture's base level.
  pub base_size: [u32; 2],
  /// Decoded level to compare.
  pub image: RgbaImage,
}

impl BumpAlignmentLevel {
  /// Decodes the level of `file` that a comparison reads.
  ///
  /// # Errors
  ///
  /// Returns an error when the level does not decode.
  pub fn read(file: &DdsFile) -> XrfResult<Self> {
    let metadata: DdsMetadata = file.metadata();

    Ok(Self {
      base_size: [metadata.width, metadata.height],
      image: file.decode_rgba(metadata.get_level_within(BumpAlignment::MEASURED_SIDE))?,
    })
  }
}
