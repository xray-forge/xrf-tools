use std::sync::Arc;

use xrf_renderer_contract::{RenderAssetSource, RenderSky, RenderSkyTextures, WeatherTextureKind};

use crate::scene::texture::weather_texture_cache::WeatherTextureCache;

/// Weather textures requested by a viewport's world from its level's source. Without a GPU or a level every sky counts
/// as resident, so the weather keeps playing.
pub(crate) struct SkyTextureRequests<'a> {
  pub cache: Option<&'a mut WeatherTextureCache>,
  pub source: Option<Arc<dyn RenderAssetSource>>,
  /// Whether clouds are drawn, so the sky also waits for their layers.
  pub is_clouded: bool,
}

impl RenderSkyTextures for SkyTextureRequests<'_> {
  fn request_sky(&mut self, sky: &RenderSky) -> bool {
    match (self.cache.as_deref_mut(), &self.source) {
      (Some(cache), Some(source)) => cache.request_sky(sky, self.is_clouded, source),
      _ => true,
    }
  }

  /// Clouds are fetched only where the view draws them, as in `request_sky`.
  fn prefetch(&mut self, reference: &str, kind: WeatherTextureKind) {
    if kind == WeatherTextureKind::Flat && !self.is_clouded {
      return;
    }

    if let (Some(cache), Some(source)) = (self.cache.as_deref_mut(), &self.source) {
      cache.request(reference, kind, source);
    }
  }
}
