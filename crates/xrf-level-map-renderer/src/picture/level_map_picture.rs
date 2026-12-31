use xrf_dds::{DdsEncoding, DdsMipChain};
use xrf_error::XrfResult;
use xrf_image::imageops::FilterType;
use xrf_image::{PngFile, Rgba, RgbaImage, TgaFile, imageops};

use crate::picture::LevelMapFormat;

/// Resizes, flattens and encodes the picture of a level map.
pub struct LevelMapPicture;

impl LevelMapPicture {
  /// Returns `map` with its longer side at most `long_side` pixels, never enlarged.
  ///
  /// For a DDS each side is rounded to whole blocks. The map is resampled to them rather than padded, because the game
  /// stretches the texture over the map's area.
  pub fn resize(map: RgbaImage, format: LevelMapFormat, long_side: u32) -> RgbaImage {
    let (width, height): (u32, u32) = Self::get_size(map.dimensions(), format, long_side);

    if (width, height) == map.dimensions() {
      map
    } else {
      // Lanczos, as `CDemoRecord` resamples its level map.
      imageops::resize(&map, width, height, FilterType::Lanczos3)
    }
  }

  /// Lays `map` over the backdrop colour `[red, green, blue]`, making it opaque.
  pub fn flatten_onto(map: &mut RgbaImage, [red, green, blue]: [u8; 3]) {
    for Rgba([r, g, b, a]) in map.pixels_mut() {
      let alpha: u16 = u16::from(*a);
      let over = |channel: u8, under: u8| -> u8 {
        ((u16::from(channel) * alpha + u16::from(under) * (255 - alpha) + 127) / 255) as u8
      };

      *r = over(*r, red);
      *g = over(*g, green);
      *b = over(*b, blue);
      *a = 255;
    }
  }

  /// Encodes `map` as a file of `format`.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be encoded.
  pub fn encode(map: RgbaImage, format: LevelMapFormat) -> XrfResult<Vec<u8>> {
    match format {
      LevelMapFormat::Png => Ok(PngFile::encode(&map)?.bytes),
      LevelMapFormat::Tga => TgaFile::encode(&map),
      LevelMapFormat::Dds(settings) => settings
        .to_encoding()
        .encode(&DdsMipChain::build(map, settings.to_mipmaps())?)?
        .write_to_bytes(),
    }
  }

  /// Returns the size in pixels that [`Self::resize`] gives a map of `width` by `height`.
  pub(crate) fn get_size((width, height): (u32, u32), format: LevelMapFormat, long_side: u32) -> (u32, u32) {
    let block: f64 = f64::from(match format {
      LevelMapFormat::Dds(_) => DdsEncoding::BLOCK_SIZE,
      LevelMapFormat::Png | LevelMapFormat::Tga => 1,
    });
    let longest: u32 = width.max(height).max(1);
    let scale: f64 = f64::from(long_side.clamp(1, longest)) / f64::from(longest);
    let side = |pixels: u32| -> u32 {
      let scaled: f64 = (f64::from(pixels) * scale).round().max(1.0);

      ((scaled / block).round().max(1.0) * block) as u32
    };

    (side(width), side(height))
  }
}
