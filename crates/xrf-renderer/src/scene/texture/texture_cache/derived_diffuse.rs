use std::borrow::Cow;

use xrf_cache::{DerivedData, DerivedDataKey};
use xrf_error::XrfResult;

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;
use crate::scene::texture::texture_cache::rebuilt_diffuse::RebuiltDiffuse;

/// Diffuse of a texture file, rebuilt for its alpha.
pub(super) struct DerivedDiffuse<'a> {
  pub(super) reference: &'a str,
  /// Content of the shipped file.
  pub(super) shipped: &'a [u8],
  /// Levels dropped below the largest.
  pub(super) dropped: u32,
  pub(super) alpha: DiffuseAlpha,
}

impl DerivedData for DerivedDiffuse<'_> {
  type Value = RebuiltDiffuse;

  fn get_label(&self) -> String {
    format!("the diffuse of '{}'", self.reference)
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    Ok(DecodedTexture::get_cached_diffuse_key(
      self.shipped,
      self.dropped,
      self.alpha,
    ))
  }

  fn restore(&self, bytes: Vec<u8>) -> XrfResult<RebuiltDiffuse> {
    RebuiltDiffuse::of_file(bytes)
  }

  fn derive(&self) -> XrfResult<RebuiltDiffuse> {
    RebuiltDiffuse::of_file(
      DecodedTexture::rebuild_diffuse(self.shipped, self.dropped, self.alpha)?.unwrap_or_default(),
    )
  }

  fn save<'a>(&self, value: &'a RebuiltDiffuse) -> XrfResult<Cow<'a, [u8]>> {
    Ok(Cow::Borrowed(&value.file))
  }
}
