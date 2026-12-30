use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_image::RgbaImage;

/// Decoder of texture files into a PNG to show or texels to measure.
pub struct AssetTextureImage;

impl AssetTextureImage {
  /// Decodes the top level of a texture file into PNG, which a webview displays natively and which is much smaller than
  /// raw pixels.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no DDS texture, or [`DdsFile::decode_rgba`] cannot decode its top level.
  pub fn encode_png(bytes: &[u8]) -> XrfResult<Vec<u8>> {
    Ok(DdsFile::read_from_bytes(bytes).and_then(|dds| dds.to_png())?.bytes)
  }

  /// Decodes the top level of a texture file into raw texels, never premultiplied or converted as a webview would.
  ///
  /// The layout is width and height as little-endian `u32`, then four RGBA bytes a texel in row-major order.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no DDS texture, or [`DdsFile::decode_rgba`] cannot decode its top level.
  pub fn decode_texels(bytes: &[u8]) -> XrfResult<Vec<u8>> {
    let image: RgbaImage = DdsFile::read_from_bytes(bytes)?.decode_rgba(0)?;
    let mut texels: Vec<u8> = Vec::with_capacity(8 + image.as_raw().len());

    texels.extend_from_slice(&image.width().to_le_bytes());
    texels.extend_from_slice(&image.height().to_le_bytes());
    texels.extend_from_slice(image.as_raw());

    Ok(texels)
  }
}
