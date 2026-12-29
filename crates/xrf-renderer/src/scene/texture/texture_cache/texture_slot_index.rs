use xrf_collections::HashMap;
use xrf_renderer_contract::strip_texture_extension;

/// Slots by the source's own `texture_lod` and scope, then by reference, so a lookup borrows both names.
///
/// A reference with an image extension and one without name the same file, so they share a slot.
#[derive(Default)]
pub(super) struct TextureSlotIndex {
  scopes: HashMap<Option<u32>, HashMap<String, HashMap<String, u32>>>,
}

impl TextureSlotIndex {
  /// Returns the slot of `reference` under `lod` and `scope`.
  pub(super) fn find(&self, lod: Option<u32>, scope: &str, reference: &str) -> Option<u32> {
    self
      .scopes
      .get(&lod)?
      .get(scope)?
      .get(strip_texture_extension(reference))
      .copied()
  }

  pub(super) fn insert(&mut self, lod: Option<u32>, scope: &str, reference: &str, slot: u32) {
    self
      .scopes
      .entry(lod)
      .or_default()
      .entry(scope.to_owned())
      .or_default()
      .insert(strip_texture_extension(reference).to_owned(), slot);
  }

  /// Removes a freed slot, and its scope once empty.
  pub(super) fn remove(&mut self, lod: Option<u32>, scope: &str, reference: &str) {
    let Some(scopes) = self.scopes.get_mut(&lod) else {
      return;
    };

    if let Some(slots) = scopes.get_mut(scope) {
      slots.remove(strip_texture_extension(reference));

      if slots.is_empty() {
        scopes.remove(scope);
      }
    }
  }
}
