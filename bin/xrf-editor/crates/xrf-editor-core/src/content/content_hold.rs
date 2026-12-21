use std::sync::Arc;

use xrf_collections::HashSet;

use crate::content::{ContentId, ContentStore};
use crate::tauri_result::TauriResult;

/// What one document holds of the [`ContentStore`]: the content its steps reach. Dropped with the document, it lets go
/// what no other holder holds.
pub struct ContentHold {
  store: ContentStore,
  holder: u64,
}

impl ContentHold {
  pub(crate) fn new(store: ContentStore, holder: u64) -> Self {
    Self { store, holder }
  }

  /// Holds `bytes`, shared with any holder of the same bytes, letting the least recently reached content of the store
  /// go while its budget is over: `bytes` too where they alone are over it.
  ///
  /// # Errors
  ///
  /// Returns an error when other bytes are held under the same id.
  pub fn put(&self, bytes: Arc<[u8]>) -> TauriResult<ContentId> {
    // Hashed before the store is locked, as every document's reads wait on that lock.
    let id: ContentId = ContentId::of(&bytes);

    self.store.lock().put(self.holder, id, bytes)?;

    Ok(id)
  }

  /// The bytes held under `id`, or `None` where the store let them go.
  pub fn get(&self, id: ContentId) -> Option<Arc<[u8]>> {
    self.store.lock().get(id)
  }

  /// Whether the store still holds `id`.
  pub fn contains(&self, id: ContentId) -> bool {
    self.store.lock().contains(id)
  }

  /// Holds only what of `kept` this holds, letting go what no holder holds any more.
  pub fn retain(&self, kept: impl IntoIterator<Item = ContentId>) {
    // Collected before the store is locked, so an iterator reading the store cannot wait on its own lock.
    let kept: HashSet<ContentId> = kept.into_iter().collect();

    self.store.lock().retain(self.holder, &kept);
  }
}

impl Drop for ContentHold {
  fn drop(&mut self) {
    self.store.lock().release(self.holder);
  }
}
