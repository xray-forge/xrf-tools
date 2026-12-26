use std::io::Cursor;

use image::{ImageFormat, ImageReader};
use serde::Serialize;

/// Size and format of a picture a webview can render, read from its header alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageShape {
  pub width: u32,
  pub height: u32,
  /// Format recognised from the bytes, whatever the file's name says.
  pub format: String,
}

impl ImageShape {
  /// Reads the shape these bytes declare, or returns `None` when they are not a supported picture.
  pub fn of_bytes(bytes: &[u8]) -> Option<Self> {
    let reader: ImageReader<Cursor<&[u8]>> = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let format: ImageFormat = reader.format()?;
    let (width, height) = reader.into_dimensions().ok()?;

    Some(Self {
      width,
      height,
      format: Self::get_format_label(format),
    })
  }

  /// Returns the display name of a format.
  fn get_format_label(format: ImageFormat) -> String {
    match format {
      ImageFormat::Png => "PNG".to_owned(),
      ImageFormat::Jpeg => "JPEG".to_owned(),
      ImageFormat::Bmp => "BMP".to_owned(),
      ImageFormat::Tga => "TGA".to_owned(),
      // Any other format takes the decoder's own name.
      other => format!("{other:?}").to_uppercase(),
    }
  }
}

#[cfg(test)]
mod tests {
  use image::{DynamicImage, RgbaImage};

  use super::ImageShape;

  fn encoded(width: u32, height: u32, format: image::ImageFormat) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();

    DynamicImage::ImageRgba8(RgbaImage::new(width, height))
      .write_to(&mut std::io::Cursor::new(&mut bytes), format)
      .unwrap();

    bytes
  }

  #[test]
  fn reads_a_size_out_of_a_header() {
    for (format, label) in [(image::ImageFormat::Png, "PNG"), (image::ImageFormat::Bmp, "BMP")] {
      let shape: ImageShape = ImageShape::of_bytes(&encoded(8, 4, format)).unwrap();

      assert_eq!((shape.width, shape.height), (8, 4));
      assert_eq!(shape.format, label);
    }
  }

  #[test]
  fn names_the_format_the_bytes_are_rather_than_the_one_a_name_claims() {
    // The format comes from the content, so a wrong extension does not matter.
    let shape: ImageShape = ImageShape::of_bytes(&encoded(2, 2, image::ImageFormat::Jpeg)).unwrap();

    assert_eq!(shape.format, "JPEG");
  }

  #[test]
  fn answers_nothing_for_bytes_that_are_not_a_picture() {
    assert_eq!(ImageShape::of_bytes(b"not a picture at all"), None);
    assert_eq!(ImageShape::of_bytes(&[]), None);
  }
}
