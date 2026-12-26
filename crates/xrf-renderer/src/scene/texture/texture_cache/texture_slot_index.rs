use xrf_collections::HashMap;

/// Slots by the source's own `texture_lod` and scope, then by reference, so a lookup borrows both names.
#[derive(Default)]
pub(super) struct TextureSlotIndex {
  scopes: HashMap<Option<u32>, HashMap<String, HashMap<String, u32>>>,
}

impl TextureSlotIndex {
  /// Returns the slot of `reference` under `lod` and `scope`.
  pub(super) fn find(&self, lod: Option<u32>, scope: &str, reference: &str) -> Option<u32> {
    self.scopes.get(&lod)?.get(scope)?.get(reference).copied()
  }

  pub(super) fn insert(&mut self, lod: Option<u32>, scope: &str, reference: &str, slot: u32) {
    self
      .scopes
      .entry(lod)
      .or_default()
      .entry(scope.to_owned())
      .or_default()
      .insert(reference.to_owned(), slot);
  }

  /// Removes a freed slot, and its scope once empty.
  pub(super) fn remove(&mut self, lod: Option<u32>, scope: &str, reference: &str) {
    let Some(scopes) = self.scopes.get_mut(&lod) else {
      return;
    };

    if let Some(slots) = scopes.get_mut(scope) {
      slots.remove(reference);

      if slots.is_empty() {
        scopes.remove(scope);
      }
    }
  }
}
