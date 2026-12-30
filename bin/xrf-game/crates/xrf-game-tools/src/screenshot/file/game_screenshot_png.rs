use serde_json::Value;
use xrf_game_presentation::GameScreenshotPlace;
use xrf_image::{PngCompression, PngEncoder};

/// Screenshot PNG: 8-bit RGBA tagged as sRGB, with the metadata JSON in one UTF-8 `iTXt` chunk under the keyword
/// `xrf-game`.
pub(crate) struct GameScreenshotPng;

impl GameScreenshotPng {
  /// Keyword of the metadata text chunk.
  pub(crate) const KEYWORD: &'static str = "xrf-game";

  /// Returns the lossless compression level for a shot filed at `place`.
  ///
  /// Player screenshots are kept, so they use the balanced level (13.7 MB for a 4K Zaton frame in 1.7 s). Captures are
  /// read once, so they use the fast level (17.3 MB in 44 ms).
  pub(crate) fn get_compression(place: GameScreenshotPlace) -> PngCompression {
    match place {
      GameScreenshotPlace::Screenshots => PngCompression::Balanced,
      GameScreenshotPlace::Captures => PngCompression::Fast,
    }
  }

  /// Encodes `pixels`, `width` by `height` RGBA, at `compression` with the `metadata` JSON in the text chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when the pixels do not fill the size or the encoder fails.
  pub(crate) fn encode(
    pixels: &[u8],
    width: u32,
    height: u32,
    metadata: &Value,
    compression: PngCompression,
  ) -> Result<Vec<u8>, String> {
    PngEncoder::new()
      .with_compression(compression)
      .with_srgb()
      .with_text(Self::KEYWORD, &metadata.to_string())
      .encode(pixels, width, height)
      .map(|png| png.bytes)
      .map_err(|error| format!("the screenshot cannot be encoded: {error}"))
  }
}
