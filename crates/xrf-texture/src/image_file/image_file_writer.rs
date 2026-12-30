use std::path::Path;

use xrf_dds::{DdsEncoding, DdsFile, DdsMetadata, DdsMipChain, DdsMipmaps, ImageFormat as DDSImageFormat, Quality};
use xrf_error::XrfResult;
use xrf_image::RgbaImage;

use crate::image_file::ImageFileReshape;

/// Writer of images as texture files.
pub struct ImageFileWriter;

impl ImageFileWriter {
  /// Mip chain of a packed UI sprite sheet: none, as in vanilla.
  ///
  /// The UI is authored on a 1024x768 canvas that is scaled up to the real resolution, so only level 0 is ever sampled.
  pub const UI_MIPMAPS: DdsMipmaps = DdsMipmaps::Disabled;

  /// Number of mip levels [`Self::UI_MIPMAPS`] produces, to compare with an existing sheet.
  pub const UI_MIPMAP_LEVELS: u32 = 1;

  /// Writes an image as a DDS file with the given format and mip chain.
  ///
  /// Sides need not be multiples of 4: the encoder pads whole blocks and the header keeps the real size.
  pub fn write_dds(path: &Path, image: &RgbaImage, format: DDSImageFormat, mipmaps: DdsMipmaps) -> XrfResult {
    Self::encode_dds(image, format, mipmaps)?.write_to_path(path)
  }

  /// Encodes an image as [`Self::write_dds`] does, without writing it.
  pub fn encode_dds(image: &RgbaImage, format: DDSImageFormat, mipmaps: DdsMipmaps) -> XrfResult<DdsFile> {
    DdsEncoding::new(format, Quality::Slow).encode(&DdsMipChain::build(image.clone(), mipmaps)?)
  }

  /// Compares the shape of the sheet about to be written at `path` with the one it replaces, if any.
  ///
  /// Packing should replace a sheet's pixels and not its size or mip chain. Packing only some of the description files
  /// that share a sheet could shrink it, for example.
  pub fn compare_replaced_dds(path: &Path, width: u32, height: u32, mipmap_levels: u32) -> Option<ImageFileReshape> {
    if !path.is_file() {
      return None;
    }

    // The header is enough, so the payload is not read.
    let metadata: DdsMetadata = match DdsFile::read_metadata_from_path(path) {
      Ok(metadata) => metadata,
      Err(error) => {
        return Some(ImageFileReshape::Unreadable {
          reason: error.to_string(),
        });
      }
    };

    (metadata.width != width || metadata.height != height || metadata.mipmap_levels != mipmap_levels).then_some(
      ImageFileReshape::Reshaped {
        width: metadata.width,
        height: metadata.height,
        mipmap_levels: metadata.mipmap_levels,
      },
    )
  }
}
