use std::path::Path;

use image::RgbaImage;
use xrf_dds::{
  DdsEncoding, DdsFile, DdsMetadata, DdsMipChain, DdsMipmaps, DdsPng, ImageFormat as DDSImageFormat, Quality,
};
use xrf_error::XrfResult;
use xrf_fs::StagedFile;

use crate::image_file::ImageFileReshape;

/// Writes an image out as the texture file a caller asked for.
pub struct ImageFileWriter;

impl ImageFileWriter {
  /// Mip chain written into a packed UI sprite sheet.
  ///
  /// None, following vanilla. The engine cannot use a chain here anyway, since the UI is authored on a 1024x768 canvas
  /// that is scaled up to the real resolution, so a sheet is magnified rather than minified and only level 0 is ever
  /// sampled.
  pub const UI_MIPMAPS: DdsMipmaps = DdsMipmaps::Disabled;

  /// Number of mip levels [`Self::UI_MIPMAPS`] produces, for comparing against an existing sheet.
  pub const UI_MIPMAP_LEVELS: u32 = 1;

  /// Write an image as a dds file with the given format and mip chain.
  ///
  /// Dimensions do not have to be multiples of 4. The block compressor pads every mip level out to whole
  /// 4x4 blocks itself and records the unpadded size in the header, so the file keeps the exact
  /// dimensions the image was built with.
  pub fn write_dds(path: &Path, image: &RgbaImage, format: DDSImageFormat, mipmaps: DdsMipmaps) -> XrfResult {
    Self::encode_dds(image, format, mipmaps)?.write_to_path(path)
  }

  /// An image as the file [`Self::write_dds`] writes, for a caller that writes it some other way.
  pub fn encode_dds(image: &RgbaImage, format: DDSImageFormat, mipmaps: DdsMipmaps) -> XrfResult<DdsFile> {
    DdsEncoding::new(format, Quality::Slow).encode(&DdsMipChain::build(image.clone(), mipmaps)?)
  }

  /// Write an image as a png file, encoded whole first and then staged as a DDS is, so a failed write leaves the file
  /// it was replacing.
  pub fn write_png(path: &Path, image: &RgbaImage) -> XrfResult {
    Ok(StagedFile::write(path, &DdsPng::encode(image)?.bytes)?)
  }

  /// How the sheet about to be written at `path` differs from the one it replaces, if it does.
  ///
  /// Packing is meant to replace a sheet's pixels, not its geometry. Canvas size and mip chain length are
  /// resource state that the packed sprite rectangles do not fully describe, so a sheet that quietly
  /// changes shape diverges from its pristine form and from the other resource repositories with nothing
  /// in the log to say so. One sheet can also be described by several description files, and packing only
  /// some of them would otherwise shrink it without a word. Nothing at `path` is no difference.
  pub fn compare_replaced_dds(path: &Path, width: u32, height: u32, mipmap_levels: u32) -> Option<ImageFileReshape> {
    if !path.is_file() {
      return None;
    }

    // The header answers all three, so the payload is never read.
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

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use image::RgbaImage;
  use xrf_fs::StagingFaults;
  use xrf_testing::{GeneratedResources, RefusedPublication};

  use super::ImageFileWriter;

  /// A PNG write that fails part way leaves the file a caller had, and nothing staged beside it, as a DDS write does.
  #[test]
  fn keeps_the_previous_png_when_publication_fails() {
    let path: PathBuf = GeneratedResources::create_dir("image_file_writer/publication")
      .expect("expect a test directory")
      .join("picture.png");

    std::fs::write(&path, b"previous").expect("expect the previous file to be written");
    StagingFaults::fail_next_write();

    assert!(ImageFileWriter::write_png(&path, &RgbaImage::new(4, 4)).is_err());
    RefusedPublication::assert_left_previous(&path, b"previous");
  }
}
