use xrf_renderer_contract::{RenderAssetSource, WeatherTextureKind};

use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;

/// The weather textures as one source reads them: a scene's, whose scope for each reference tells its file apart from
/// another installation's of the same reference.
#[derive(Clone, Copy)]
pub(crate) struct WeatherTextures<'a> {
  cache: &'a WeatherTextureCache,
  source: &'a dyn RenderAssetSource,
}

impl<'a> WeatherTextures<'a> {
  pub(crate) fn new(cache: &'a WeatherTextureCache, source: &'a dyn RenderAssetSource) -> Self {
    Self { cache, source }
  }

  /// Whether a texture is up or given up on for good; none counts as settled.
  pub(crate) fn is_settled(&self, reference: Option<&str>) -> bool {
    reference.is_none_or(|reference| {
      self
        .cache
        .is_settled(self.source.get_texture_scope(reference), Some(reference))
    })
  }

  /// Whether a texture is up, rather than standing in for itself.
  pub(crate) fn is_up(&self, reference: &str) -> bool {
    self.cache.is_up(self.source.get_texture_scope(reference), reference)
  }

  /// A texture's upload; none until uploaded.
  pub(crate) fn get_upload(&self, reference: &str) -> Option<WeatherTextureUpload> {
    self
      .cache
      .get_upload(self.source.get_texture_scope(reference), reference)
  }

  /// What samples a texture: its own once up, its kind's placeholder before, or for none.
  pub(crate) fn get_view(&self, reference: Option<&str>, kind: WeatherTextureKind) -> &'a wgpu::TextureView {
    let scope: &str = reference.map_or("", |reference| self.source.get_texture_scope(reference));

    self.cache.get_view(scope, reference, kind)
  }
}
