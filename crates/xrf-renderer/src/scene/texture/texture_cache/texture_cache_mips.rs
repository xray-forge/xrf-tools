use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_renderer_contract::RenderTextureQuality;

use crate::scene::texture::streaming::streamed_texture::StreamedTexture;
use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::streamed_texture_read::StreamedTextureRead;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_mip_chain::TextureMipChain;
use crate::scene::texture::texture_mip_policy::TextureMipPolicy;

impl TextureCache {
  /// Sets the texture quality of sources without their own, and whether the streamed textures keep only the mips their
  /// views need.
  ///
  /// A texture whose mips change is loaded again and shows its old ones until the new arrive.
  pub(crate) fn set_quality(&mut self, quality: RenderTextureQuality, is_streaming: bool) {
    if quality == self.quality && is_streaming == self.is_streaming {
      return;
    }

    if is_streaming && !self.is_streaming {
      self.slots.iter_mut().for_each(TextureSlot::start_streaming);
    }

    self.quality = quality;
    self.is_streaming = is_streaming;
    self.revision += 1;

    for slot in 0..self.slots.len() as u32 {
      self.update_mips(slot);
    }
  }

  /// Returns the counter raised when a texture is uploaded or the quality changes.
  pub(crate) fn get_revision(&self) -> u64 {
    self.revision
  }

  /// Returns the slots in use whose mips the streamer chooses, with what is resident of each; none while streaming is
  /// off. One not uploaded yet, or whose file has no smaller mips, is left out.
  pub(crate) fn list_streamed(&self) -> impl Iterator<Item = StreamedTexture> + '_ {
    self
      .slots
      .iter()
      .enumerate()
      .filter(|(_, slot)| self.is_streaming && slot.policy == TextureMipPolicy::Streamed && slot.released.is_none())
      .filter_map(|(index, slot)| {
        let chain: TextureMipChain = slot.chain.filter(|chain| chain.max_first_mip > 0)?;

        Some(StreamedTexture {
          slot: index as u32,
          chain,
          mip: chain.find_mip(slot.max_size),
          limit_mip: chain.find_mip(self.get_quality(slot).get_max_size()),
          bytes: slot.bytes,
          has_failed: slot.has_failed_mips,
        })
      })
  }

  /// Sets the `footprints` by slot that first reads of streamed textures choose their mips by; without one, a texture is
  /// first read at `MIN_STREAMED_SIZE`.
  pub(crate) fn set_footprints(&self, footprints: Arc<HashMap<u32, TextureFootprint>>) {
    self.footprints.set(footprints);
  }

  /// Returns the footprint by which a first read of `slot` would choose its mips.
  #[cfg(test)]
  pub(crate) fn find_footprint(&self, slot: u32) -> Option<TextureFootprint> {
    self.footprints.find(slot)
  }

  /// Sets the size the views need of a streamed slot, and loads it again when that changes its mips.
  pub(crate) fn stream(&mut self, slot: u32, size: u32) {
    self.slots[slot as usize].streamed_size = size;
    self.update_mips(slot);
  }

  /// Returns whether every slot shows the mips last chosen for it, bound for the draws.
  pub(crate) fn has_settled_mips(&self) -> bool {
    !self.has_changed_mips && !self.slots.iter().any(|slot| slot.is_changing_mips)
  }

  /// Loads a slot again when its maximum size now selects other mips than its last load.
  pub(super) fn update_mips(&mut self, index: u32) {
    let slot: &TextureSlot = &self.slots[index as usize];
    let max_size: u32 = self.get_max_size(slot);

    if !slot.is_resident() || max_size == slot.max_size {
      return;
    }

    if slot
      .chain
      .is_some_and(|chain| chain.find_mip(max_size) == chain.find_mip(slot.max_size))
    {
      self.slots[index as usize].max_size = max_size;

      return;
    }

    let is_uploaded: bool = slot.bytes > 0;

    self.load_again(index);
    self.slots[index as usize].is_changing_mips = is_uploaded;
  }

  /// Returns the most texels a side a slot's texture keeps.
  pub(super) fn get_max_size(&self, slot: &TextureSlot) -> u32 {
    let limit: u32 = self.get_quality(slot).get_max_size();

    match slot.policy {
      TextureMipPolicy::Streamed if self.is_streaming => limit.min(slot.streamed_size),
      TextureMipPolicy::Streamed | TextureMipPolicy::Limited => limit,
      TextureMipPolicy::Unlimited => u32::MAX,
    }
  }

  /// Returns the read of a streamed slot whose mips the streamer cannot have chosen, since its size is not known yet.
  pub(super) fn get_streamed_read(&self, slot: u32) -> Option<StreamedTextureRead> {
    let held: &TextureSlot = &self.slots[slot as usize];

    (self.is_streaming && held.policy == TextureMipPolicy::Streamed && held.chain.is_none()).then(|| {
      StreamedTextureRead {
        slot,
        footprints: self.footprints.clone(),
        limit_size: self.get_quality(held).get_max_size(),
      }
    })
  }

  fn get_quality(&self, slot: &TextureSlot) -> RenderTextureQuality {
    slot.get_own_quality().unwrap_or(self.quality)
  }
}
