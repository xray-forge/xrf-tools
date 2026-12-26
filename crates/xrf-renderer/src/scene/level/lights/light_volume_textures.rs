use crate::scene::texture::texture_cache::TextureCache;

/// Texture slots every light's shafts sample: the noise, and the extended engine's projector. Missing before the
/// level's lights are read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightVolumeTextures {
  pub noise: u32,
  pub projector: u32,
}

impl Default for LightVolumeTextures {
  fn default() -> Self {
    Self {
      noise: TextureCache::MISSING_SLOT,
      projector: TextureCache::MISSING_SLOT,
    }
  }
}
