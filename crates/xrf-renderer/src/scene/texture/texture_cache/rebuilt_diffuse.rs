use xrf_error::XrfResult;

use crate::scene::texture::decoded_texture::DecodedTexture;

/// Diffuse rebuilt for its alpha (`DecodedTexture::rebuild_diffuse`), with the file it is kept as.
pub(super) struct RebuiltDiffuse {
  /// Rebuilt DDS file; empty when the rebuild changes nothing.
  pub(super) file: Vec<u8>,
  /// Texture of `file`; `None` when the shipped file is used.
  pub(super) texture: Option<DecodedTexture>,
}

impl RebuiltDiffuse {
  /// Decodes the rebuilt `file`, where an empty one stands for the shipped file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not parse or decode.
  pub(super) fn of_file(file: Vec<u8>) -> XrfResult<Self> {
    let texture: Option<DecodedTexture> = if file.is_empty() {
      None
    } else {
      Some(DecodedTexture::from_dds(&file)?)
    };

    Ok(Self { file, texture })
  }
}
