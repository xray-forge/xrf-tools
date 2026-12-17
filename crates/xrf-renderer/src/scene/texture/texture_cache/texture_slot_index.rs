use xrf_collections::HashMap;
use xrf_renderer_contract::RenderAssetSource;

/// Where each texture's slot is: by how finely its source has it load, where it says, and the scope it resolves in;
/// then by reference, so a lookup borrows both names.
#[derive(Default)]
pub(super) struct TextureSlotIndex {
  scopes: HashMap<Option<u32>, HashMap<String, HashMap<String, u32>>>,
}

impl TextureSlotIndex {
  /// The slot `source` has the texture of `reference` in.
  pub(super) fn find(&self, source: &dyn RenderAssetSource, reference: &str) -> Option<u32> {
    self
      .scopes
      .get(&source.get_texture_lod())?
      .get(source.get_texture_scope())?
      .get(reference)
      .copied()
  }

  pub(super) fn insert(&mut self, source: &dyn RenderAssetSource, reference: &str, slot: u32) {
    self
      .scopes
      .entry(source.get_texture_lod())
      .or_default()
      .entry(source.get_texture_scope().to_owned())
      .or_default()
      .insert(reference.to_owned(), slot);
  }

  /// Forgets a freed slot, and a scope with none left.
  pub(super) fn remove(&mut self, source: &dyn RenderAssetSource, reference: &str) {
    let (lod, scope): (Option<u32>, &str) = (source.get_texture_lod(), source.get_texture_scope());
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
