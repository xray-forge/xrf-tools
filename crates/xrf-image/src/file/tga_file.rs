use image::codecs::tga::TgaEncoder;
use image::{ExtendedColorType, ImageEncoder, RgbaImage};
use xrf_error::{MapXrfErr, XrfResult};

/// Truevision TGA pictures.
pub struct TgaFile;

impl TgaFile {
  /// Encodes `image` as an uncompressed 32-bit TGA, as the engine's `CDemoRecord` writes.
  ///
  /// # Errors
  ///
  /// Returns an error when a side is zero or longer than the 65535 pixels a TGA can state.
  pub fn encode(image: &RgbaImage) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    TgaEncoder::new(&mut bytes)
      .disable_rle()
      .write_image(image.as_raw(), image.width(), image.height(), ExtendedColorType::Rgba8)
      .map_invalid_err()?;

    Ok(bytes)
  }
}

#[cfg(test)]
mod tests {
  use image::{ImageFormat, Rgba, RgbaImage};

  use super::TgaFile;

  #[test]
  fn writes_every_pixel_uncompressed() {
    let picture: RgbaImage = RgbaImage::from_fn(5, 3, |x, y| Rgba([x as u8, y as u8, 7, 200]));
    let bytes: Vec<u8> = TgaFile::encode(&picture).expect("the picture encodes");

    // Image type 2 is uncompressed true colour.
    assert_eq!(bytes[2], 2);
    assert_eq!(
      image::load_from_memory_with_format(&bytes, ImageFormat::Tga)
        .expect("the TGA decodes")
        .into_rgba8(),
      picture
    );
  }
}
