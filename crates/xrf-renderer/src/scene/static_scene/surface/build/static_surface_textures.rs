use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_material::TerrainMaterialLayer;
use xrf_renderer_contract::RenderAssetSource;

use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Textures that surfaces being built request: the cache, the source that reads them, and the slots sampled so far.
pub(crate) struct StaticSurfaceTextures<'a> {
  pub cache: &'a mut TextureCache,
  pub source: &'a Arc<dyn RenderAssetSource>,
  pub sampled: &'a mut BTreeSet<u32>,
  /// Whether the surfaces are the level's, whose sectors tell the streamer where they are seen
  /// (`TextureStreamingBounds`).
  pub is_streamed: bool,
}

impl StaticSurfaceTextures<'_> {
  /// Returns the slot of a texture, streamed on a level's surface.
  pub(crate) fn request(&mut self, reference: &str, role: TextureRole) -> u32 {
    if self.is_streamed {
      self
        .cache
        .request_streamed(reference, role, self.source, &mut *self.sampled)
    } else {
      self.request_limited(reference, role)
    }
  }

  /// Returns the slot of the height of a terrain's `layer`.
  pub(crate) fn request_height(&mut self, layer: &TerrainMaterialLayer) -> u32 {
    self
      .cache
      .request_height(layer, self.is_streamed, self.source, &mut *self.sampled)
  }

  /// Returns the slot of a texture that only the texture quality limits, as its coordinate is not the base's.
  pub(crate) fn request_limited(&mut self, reference: &str, role: TextureRole) -> u32 {
    self.cache.request(reference, role, self.source, &mut *self.sampled)
  }
}
