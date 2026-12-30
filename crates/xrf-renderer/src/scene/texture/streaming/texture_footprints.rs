use std::sync::{Arc, PoisonError, RwLock};

use xrf_collections::HashMap;

use crate::scene::texture::streaming::texture_footprint::TextureFootprint;

/// Footprints of the last measurement by texture slot, shared with the loader threads, so a texture's first read
/// already keeps the mips its views need.
#[derive(Clone, Debug, Default)]
pub(crate) struct TextureFootprints(Arc<RwLock<Arc<HashMap<u32, TextureFootprint>>>>);

impl TextureFootprints {
  /// Replaces the footprints of every slot.
  pub(crate) fn set(&self, footprints: Arc<HashMap<u32, TextureFootprint>>) {
    *self.0.write().unwrap_or_else(PoisonError::into_inner) = footprints;
  }

  /// Returns the footprint on a slot's texture, or `None` before one is measured.
  pub(crate) fn find(&self, slot: u32) -> Option<TextureFootprint> {
    self
      .0
      .read()
      .unwrap_or_else(PoisonError::into_inner)
      .get(&slot)
      .copied()
  }
}
