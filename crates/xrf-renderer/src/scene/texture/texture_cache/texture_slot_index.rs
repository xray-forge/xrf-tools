use xrf_collections::HashMap;

/// Where each texture's slot is: by how finely its source has it load, where it says, and the scope its reference
/// resolves in; then by reference, so a lookup borrows both names.
#[derive(Default)]
pub(super) struct TextureSlotIndex {
  scopes: HashMap<Option<u32>, HashMap<String, HashMap<String, u32>>>,
}

impl TextureSlotIndex {
  /// The slot a texture of `reference` has under `lod` and `scope`.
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

  /// Forgets a freed slot, and a scope with none left.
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
