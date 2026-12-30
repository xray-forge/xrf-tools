use std::io::Cursor;
use std::path::Path;

use image::{ImageFormat, ImageReader, RgbaImage};
use png::Decoder;
use xrf_error::{MapXrfErr, XrfResult};
use xrf_fs::StagedFile;

use crate::file::PngEncoder;

/// Picture encoded as PNG, with its size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PngFile {
  pub width: u32,
  pub height: u32,
  pub bytes: Vec<u8>,
}

impl PngFile {
  /// Encodes `image` with the default settings of [`PngEncoder`].
  ///
  /// # Errors
  ///
  /// Returns the errors of [`PngEncoder::encode`].
  pub fn encode(image: &RgbaImage) -> XrfResult<Self> {
    PngEncoder::new().encode(image.as_raw(), image.width(), image.height())
  }

  /// Writes the PNG to `path`, staged so that a failed write leaves the replaced file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub fn write_to_path(&self, path: &Path) -> XrfResult {
    Ok(StagedFile::write(path, &self.bytes)?)
  }

  /// Decodes a PNG of any colour type to RGBA.
  ///
  /// # Errors
  ///
  /// Returns an error when `bytes` are not a valid PNG, or decoding takes more memory than the decoder's limit.
  pub fn decode(bytes: &[u8]) -> XrfResult<RgbaImage> {
    Self::read(ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png))
  }

  /// Decodes as [`Self::decode`] does, without the decoder's limit of 512 MB.
  ///
  /// Only for a file of our own making, as a small PNG can claim any size.
  ///
  /// # Errors
  ///
  /// Returns an error when `bytes` are not a valid PNG.
  pub fn decode_unlimited(bytes: &[u8]) -> XrfResult<RgbaImage> {
    let mut reader: ImageReader<Cursor<&[u8]>> = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);

    reader.no_limits();

    Self::read(reader)
  }

  /// Returns the UTF-8 text chunk (`iTXt`) under `keyword` ahead of the pixels, or `None` when absent or not a PNG.
  pub fn read_text(bytes: &[u8], keyword: &str) -> Option<String> {
    Decoder::new(Cursor::new(bytes))
      .read_info()
      .ok()?
      .info()
      .utf8_text
      .iter()
      .find(|chunk| chunk.keyword == keyword)?
      .get_text()
      .ok()
  }

  fn read(reader: ImageReader<Cursor<&[u8]>>) -> XrfResult<RgbaImage> {
    Ok(reader.decode().map_invalid_err()?.into_rgba8())
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;
  use std::path::PathBuf;

  use image::{GrayImage, ImageFormat, Luma, Rgba, RgbaImage};
  use xrf_fs::StagingFaults;
  use xrf_testing::{GeneratedResources, RefusedPublication};

  use super::PngFile;

  #[test]
  fn decodes_a_grey_png_as_opaque_pixels() {
    let mut bytes: Vec<u8> = Vec::new();

    GrayImage::from_pixel(3, 2, Luma([90]))
      .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
      .expect("the picture encodes");

    assert_eq!(
      PngFile::decode(&bytes).expect("the PNG decodes"),
      RgbaImage::from_pixel(3, 2, Rgba([90, 90, 90, 255]))
    );
  }

  #[test]
  fn refuses_what_is_no_whole_png() {
    let png: PngFile = PngFile::encode(&RgbaImage::new(8, 8)).expect("the picture encodes");

    assert!(PngFile::decode(b"not a png").is_err());
    assert!(PngFile::decode(&png.bytes[..png.bytes.len() / 2]).is_err());
    assert!(PngFile::decode_unlimited(&png.bytes[..png.bytes.len() / 2]).is_err());
    assert_eq!(PngFile::read_text(b"not a png", "key"), None);
  }

  #[test]
  fn keeps_the_previous_png_when_publication_fails() {
    let path: PathBuf = GeneratedResources::create_dir("xrf-image/publication")
      .expect("expect a test directory")
      .join("picture.png");

    xrf_fs::write(&path, b"previous").expect("expect the previous file to be written");
    StagingFaults::fail_next_write();

    let png: PngFile = PngFile::encode(&RgbaImage::new(4, 4)).expect("the picture encodes");

    assert!(png.write_to_path(&path).is_err());
    RefusedPublication::assert_left_previous(&path, b"previous");
  }
}
