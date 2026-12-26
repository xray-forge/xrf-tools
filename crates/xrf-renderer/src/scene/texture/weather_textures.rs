use xrf_renderer_contract::{RenderAssetSource, WeatherTextureKind};

use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;

/// Weather textures as one source resolves them, so its scope separates its files from another installation's.
#[derive(Clone, Copy)]
pub(crate) struct WeatherTextures<'a> {
  cache: &'a WeatherTextureCache,
  source: &'a dyn RenderAssetSource,
}

impl<'a> WeatherTextures<'a> {
  pub(crate) fn new(cache: &'a WeatherTextureCache, source: &'a dyn RenderAssetSource) -> Self {
    Self { cache, source }
  }

  /// Returns whether a texture is uploaded or has failed; true for `None`.
  pub(crate) fn is_settled(&self, reference: Option<&str>) -> bool {
    reference.is_none_or(|reference| {
      self
        .cache
        .is_settled(self.source.get_texture_scope(reference), Some(reference))
    })
  }

  /// Returns whether a texture is uploaded, rather than shown by its placeholder.
  pub(crate) fn is_up(&self, reference: &str) -> bool {
    self.cache.is_up(self.source.get_texture_scope(reference), reference)
  }

  /// Returns the last upload of a texture, or `None` before the first.
  pub(crate) fn get_upload(&self, reference: &str) -> Option<WeatherTextureUpload> {
    self
      .cache
      .get_upload(self.source.get_texture_scope(reference), reference)
  }

  /// Returns the view of a texture, or its kind's placeholder before the upload or for `None`.
  pub(crate) fn get_view(&self, reference: Option<&str>, kind: WeatherTextureKind) -> &'a wgpu::TextureView {
    let scope: &str = reference.map_or("", |reference| self.source.get_texture_scope(reference));

    self.cache.get_view(scope, reference, kind)
  }
}
