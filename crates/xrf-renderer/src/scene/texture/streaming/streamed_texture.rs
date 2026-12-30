use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_mip_chain::TextureMipChain;

/// Texture whose resident mips the streamer chooses (`TextureMipPolicy::Streamed`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct StreamedTexture {
  pub slot: u32,
  /// Mips of its file, and the first one uploaded.
  pub chain: TextureMipChain,
  /// First mip chosen for it, uploaded or still loading.
  pub mip: u32,
  /// First mip its texture quality allows.
  pub limit_mip: u32,
  /// GPU bytes of the uploaded mips.
  pub bytes: u64,
  /// Whether other mips could not be loaded, so they are chosen again only once the views are measured again.
  pub has_failed: bool,
}

impl StreamedTexture {
  /// Returns the coarsest first mip it is streamed at (`TextureCache::MIN_STREAMED_SIZE`).
  pub(crate) fn get_coarsest_mip(&self) -> u32 {
    self.limit_mip.max(self.chain.find_mip(TextureCache::MIN_STREAMED_SIZE))
  }

  /// Returns about the bytes it takes from `mip` on: each mip has a quarter of the texels of the one above.
  pub(crate) fn estimate_bytes(&self, mip: u32) -> u64 {
    if mip >= self.chain.first_mip {
      self.bytes >> (2 * (mip - self.chain.first_mip))
    } else {
      self.bytes << (2 * (self.chain.first_mip - mip))
    }
  }
}
