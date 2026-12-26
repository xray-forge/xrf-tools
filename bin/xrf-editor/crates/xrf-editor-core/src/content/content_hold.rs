use std::sync::Arc;

use xrf_collections::HashSet;

use crate::content::{ContentId, ContentStore};
use crate::tauri_result::TauriResult;

/// One document's hold on content of the [`ContentStore`]. Dropping it releases everything no other document holds.
pub struct ContentHold {
  store: ContentStore,
  holder: u64,
}

impl ContentHold {
  pub(crate) fn new(store: ContentStore, holder: u64) -> Self {
    Self { store, holder }
  }

  /// Holds `bytes` and returns their id, sharing the storage with other holders of the same bytes.
  ///
  /// When the store goes over its budget, it drops the least recently used content, even `bytes` when they alone exceed
  /// it.
  ///
  /// # Errors
  ///
  /// Returns an error when other bytes are already stored under the same id.
  pub fn put(&self, bytes: Arc<[u8]>) -> TauriResult<ContentId> {
    // Hashed before the store is locked, because every document's reads wait on that lock.
    let id: ContentId = ContentId::of(&bytes);

    self.store.lock().put(self.holder, id, bytes)?;

    Ok(id)
  }

  /// Returns the bytes stored under `id`, or `None` when the store dropped them.
  pub fn get(&self, id: ContentId) -> Option<Arc<[u8]>> {
    self.store.lock().get(id)
  }

  /// Returns whether the store still has the content `id`.
  pub fn contains(&self, id: ContentId) -> bool {
    self.store.lock().contains(id)
  }

  /// Releases everything this hold has except `kept`, and drops the content no document holds any more.
  pub fn retain(&self, kept: impl IntoIterator<Item = ContentId>) {
    // Collected before the store is locked, so an iterator that reads the store does not deadlock.
    let kept: HashSet<ContentId> = kept.into_iter().collect();

    self.store.lock().retain(self.holder, &kept);
  }
}

impl Drop for ContentHold {
  fn drop(&mut self) {
    self.store.lock().release(self.holder);
  }
}
