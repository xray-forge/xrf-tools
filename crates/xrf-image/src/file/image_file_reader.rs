use std::io::Cursor;
use std::path::Path;

use image::{DynamicImage, ImageFormat, ImageReader, ImageResult, Limits, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_fs::format_path;

/// Reader of authoring images as RGBA pixels.
pub struct ImageFileReader;

impl ImageFileReader {
  /// Most bytes a decoded file may take: 16384 by 16384 pixels, the largest texture of Direct3D 11, at 16 bits a
  /// channel, and half as much again for the decoder. `image` stops at 512 MiB by default, below a large level map.
  const MAX_DECODED_BYTES: u64 = 3 << 30;

  /// Reads a BMP, DDS, JPEG, PNG or TGA image as RGBA, in the format its extension names.
  ///
  /// # Errors
  ///
  /// Returns an error naming the path when the file cannot be read or decoded, takes over 3 GiB decoded, or its
  /// extension names no supported format.
  pub fn read_rgba<P: AsRef<Path>>(path: P) -> XrfResult<RgbaImage> {
    Ok(
      Self::open(path.as_ref())
        .map_err(|error| XrfError::invalid(format!("Failed to read image {}: {error}", format_path(path.as_ref()))))?
        .into_rgba8(),
    )
  }

  /// Decodes a PNG or a JPEG in memory as RGBA, whichever its bytes are.
  ///
  /// # Errors
  ///
  /// Returns an error when `bytes` are neither or do not decode, or a side has over `max_side` pixels.
  pub fn decode_png_or_jpeg(bytes: &[u8], max_side: u32) -> XrfResult<RgbaImage> {
    let format: ImageFormat = image::guess_format(bytes)
      .ok()
      .filter(|it| matches!(it, ImageFormat::Png | ImageFormat::Jpeg))
      .ok_or_else(|| XrfError::invalid("The picture is neither PNG nor JPEG"))?;
    let new_reader = || ImageReader::with_format(Cursor::new(bytes), format);
    let (width, height): (u32, u32) = new_reader().into_dimensions().map_invalid_err()?;

    // A small file can claim any size, so the size is checked before memory is taken for it.
    if width.max(height) > max_side {
      return Err(XrfError::invalid(format!(
        "The picture of {width}x{height} is over {max_side} pixels a side"
      )));
    }

    Ok(new_reader().decode().map_invalid_err()?.into_rgba8())
  }

  /// Reads the width and height of the image at `path` from its header, in the format its extension names.
  ///
  /// Only the header is read from the file, as a level map can be too large to read whole for its size.
  ///
  /// # Errors
  ///
  /// Returns an error when the file or its header cannot be read, or its extension names no supported format.
  pub fn read_size(path: &Path) -> XrfResult<(u32, u32)> {
    image::image_dimensions(path).map_invalid_err()
  }

  /// Decodes the image at `path` in the format its extension names, as `image::open` does.
  ///
  /// Reads the file whole and decodes it from memory, as every decode of pixels here does, because `image` compiles
  /// each codec again for every reader type.
  fn open(path: &Path) -> ImageResult<DynamicImage> {
    let format: ImageFormat = ImageFormat::from_path(path)?;
    let bytes: Vec<u8> = xrf_fs::read(path)?;
    let mut reader = ImageReader::with_format(Cursor::new(bytes.as_slice()), format);
    let mut limits: Limits = Limits::default();

    limits.max_alloc = Some(Self::MAX_DECODED_BYTES);
    reader.limits(limits);
    reader.decode()
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;
  use std::path::PathBuf;

  use image::{DynamicImage, ImageFormat, RgbImage, RgbaImage};
  use xrf_testing::GeneratedResources;

  use super::ImageFileReader;

  fn written(name: &str, format: ImageFormat) -> PathBuf {
    let mut bytes: Vec<u8> = Vec::new();

    DynamicImage::ImageRgb8(RgbImage::new(3, 2))
      .write_to(&mut Cursor::new(&mut bytes), format)
      .expect("picture encodes");

    GeneratedResources::write(&format!("xrf-image/image-reader/{name}"), bytes).expect("picture written")
  }

  #[test]
  fn decodes_each_raster_format_an_x_ray_tree_carries() {
    for (name, format) in [
      ("picture.bmp", ImageFormat::Bmp),
      ("picture.jpg", ImageFormat::Jpeg),
      ("picture.png", ImageFormat::Png),
      ("picture.tga", ImageFormat::Tga),
    ] {
      let image: RgbaImage = ImageFileReader::read_rgba(written(name, format)).expect("picture decodes");

      assert_eq!((image.width(), image.height()), (3, 2), "{name}");
      assert_eq!(
        ImageFileReader::read_size(&written(name, format)).expect("the header reads"),
        (3, 2),
        "{name}"
      );
    }
  }

  #[test]
  fn decodes_a_png_or_a_jpeg_in_memory_within_a_size() {
    let encode = |format: ImageFormat| {
      let mut bytes: Vec<u8> = Vec::new();

      DynamicImage::ImageRgb8(RgbImage::new(3, 2))
        .write_to(&mut Cursor::new(&mut bytes), format)
        .expect("picture encodes");

      bytes
    };

    for format in [ImageFormat::Png, ImageFormat::Jpeg] {
      let bytes: Vec<u8> = encode(format);

      assert_eq!(
        ImageFileReader::decode_png_or_jpeg(&bytes, 3)
          .expect("picture decodes")
          .dimensions(),
        (3, 2)
      );
      assert!(ImageFileReader::decode_png_or_jpeg(&bytes, 2).is_err());
      assert!(ImageFileReader::decode_png_or_jpeg(&bytes[..bytes.len() / 3], 3).is_err());
    }

    assert!(ImageFileReader::decode_png_or_jpeg(&encode(ImageFormat::Bmp), 3).is_err());
    assert!(ImageFileReader::decode_png_or_jpeg(b"", 3).is_err());
  }

  #[test]
  fn the_extension_picks_the_decoder_rather_than_the_bytes() {
    assert!(ImageFileReader::read_rgba(written("png-bytes.bmp", ImageFormat::Png)).is_err());
  }

  #[test]
  fn a_format_left_out_of_the_build_is_refused_naming_the_path() {
    let error: String = ImageFileReader::read_rgba(written("picture.webp", ImageFormat::Png))
      .expect_err("WebP is not built")
      .to_string();

    assert!(error.contains("picture.webp"), "got: {error}");
  }
}
