use std::borrow::Cow;

use xrf_cache::{DerivedData, DerivedDataKey};
use xrf_error::{XrfError, XrfResult};

use crate::scene::texture::decoded_texture::DecodedTexture;

/// Heights of a terrain detail, integrated from its bump.
pub(super) struct DerivedHeights<'a> {
  pub(super) reference: &'a str,
  /// Content of the bump's file.
  pub(super) bump: &'a [u8],
  /// Levels dropped below the largest.
  pub(super) dropped: u32,
}

impl DerivedData for DerivedHeights<'_> {
  type Value = DecodedTexture;

  fn get_label(&self) -> String {
    format!("the heights of '{}'", self.reference)
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    Ok(DecodedTexture::get_cached_height_key(self.bump, self.dropped))
  }

  fn restore(&self, bytes: Vec<u8>) -> XrfResult<DecodedTexture> {
    DecodedTexture::from_cached_height(&bytes)
      .ok_or_else(|| XrfError::invalid("the bytes do not hold a whole chain of heights"))
  }

  fn derive(&self) -> XrfResult<DecodedTexture> {
    DecodedTexture::from_bump_heights(self.bump, self.dropped)
  }

  fn save<'a>(&self, value: &'a DecodedTexture) -> XrfResult<Cow<'a, [u8]>> {
    Ok(Cow::Owned(value.to_cached_height()))
  }
}
