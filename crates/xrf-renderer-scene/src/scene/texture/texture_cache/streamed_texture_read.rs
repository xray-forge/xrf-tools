use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::streaming::texture_footprints::TextureFootprints;
use crate::scene::texture::texture_mip_chain::TextureMipChain;

/// First read of a streamed texture, whose size is known only then, so the reader finds the mips its views need.
pub(super) struct StreamedTextureRead {
  pub(super) slot: u32,
  pub(super) footprints: TextureFootprints,
  /// Most texels a side its texture quality keeps.
  pub(super) limit_size: u32,
}

impl StreamedTextureRead {
  /// Returns the texels a side the views need of a whole `texture`, at least `least_size`, which is all it keeps before
  /// its views are measured.
  pub(super) fn find_size(&self, texture: &DecodedTexture, least_size: u32) -> u32 {
    self.footprints.find(self.slot).map_or(least_size, |footprint| {
      let chain: TextureMipChain = TextureMipChain::of(texture);

      chain
        .get_size(TextureFootprint::find_mip(footprint.load, &chain))
        .min(self.limit_size)
        .max(least_size)
    })
  }
}
