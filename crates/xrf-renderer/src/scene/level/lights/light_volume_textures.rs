use crate::scene::texture::texture_cache::TextureCache;

/// The texture slots every light's shafts sample: the noise breaking them, and the projector the extended engine
/// draws them through; missing before a level's lights are read.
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
