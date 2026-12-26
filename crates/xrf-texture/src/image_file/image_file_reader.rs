use std::path::Path;

use image::{DynamicImage, ImageFormat, ImageResult, RgbaImage};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

/// Reader of authoring images as RGBA pixels.
pub struct ImageFileReader;

impl ImageFileReader {
  /// Reads a BMP, DDS, JPEG, PNG or TGA image as RGBA, in the format its extension names.
  ///
  /// # Errors
  ///
  /// Returns an error naming the path when the file cannot be read or its extension names no supported format.
  pub fn read_rgba<P: AsRef<Path>>(path: P) -> XrfResult<RgbaImage> {
    Ok(
      Self::decode(path.as_ref())
        .map_err(|error| XrfError::invalid(format!("Failed to read image {}: {error}", format_path(path.as_ref()))))?
        .to_rgba8(),
    )
  }

  /// Decodes the image at `path` in the format its extension names, as `image::open` does.
  ///
  /// The file is read whole and decoded from a borrowed cursor like every other decode in the workspace, because
  /// `image` compiles each codec once per reader type.
  ///
  /// # Errors
  ///
  /// Returns an error when the extension names no format the decoder knows, or the file cannot be read or decoded.
  pub fn decode(path: &Path) -> ImageResult<DynamicImage> {
    let format: ImageFormat = ImageFormat::from_path(path)?;

    image::load_from_memory_with_format(&xrf_fs::read(path)?, format)
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;
  use std::path::PathBuf;

  use image::{DynamicImage, ImageFormat, RgbImage};
  use xrf_testing::GeneratedResources;

  use super::ImageFileReader;

  fn written(name: &str, format: ImageFormat) -> PathBuf {
    let mut bytes: Vec<u8> = Vec::new();

    DynamicImage::ImageRgb8(RgbImage::new(3, 2))
      .write_to(&mut Cursor::new(&mut bytes), format)
      .expect("picture encodes");

    GeneratedResources::write(&format!("xrf-texture/image-reader/{name}"), bytes).expect("picture written")
  }

  #[test]
  fn decodes_each_raster_format_an_x_ray_tree_carries() {
    for (name, format) in [
      ("picture.bmp", ImageFormat::Bmp),
      ("picture.jpg", ImageFormat::Jpeg),
      ("picture.png", ImageFormat::Png),
      ("picture.tga", ImageFormat::Tga),
    ] {
      let image: DynamicImage = ImageFileReader::decode(&written(name, format)).expect("picture decodes");

      assert_eq!((image.width(), image.height()), (3, 2), "{name}");
    }
  }

  #[test]
  fn the_extension_picks_the_decoder_rather_than_the_bytes() {
    assert!(ImageFileReader::decode(&written("png-bytes.bmp", ImageFormat::Png)).is_err());
  }

  #[test]
  fn a_format_left_out_of_the_build_is_refused_naming_the_path() {
    let error: String = ImageFileReader::read_rgba(written("picture.webp", ImageFormat::Png))
      .expect_err("WebP is not built")
      .to_string();

    assert!(error.contains("picture.webp"), "got: {error}");
  }
}
