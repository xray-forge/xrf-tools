use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_units::BYTES_PER_MEGABYTE;

use crate::content::ContentHold;
use crate::content::content_store_state::ContentStoreState;

/// Bulk content used by the edit steps of open documents, such as a texture as read or an encode of it.
///
/// Each content is stored once by its id, under one budget for the application, and the least recently used is dropped
/// first. A document holds content through a [`ContentHold`]. Clones share the store.
#[derive(Clone)]
pub struct ContentStore {
  state: Arc<Mutex<ContentStoreState>>,
}

impl ContentStore {
  /// Default budget in bytes, 1 GiB.
  ///
  /// A 4096 texel square texture with mipmaps takes 10.7 MiB in BC1, 21.3 MiB in BC2, BC3 or BC7, and 85.3 MiB
  /// uncompressed. One reading with every encode compared takes 171 MiB, so several fit. At 8192 texels the encodes
  /// alone take 683 MiB, and an older reading is dropped for them.
  pub const BUDGET: u64 = 1024 * BYTES_PER_MEGABYTE;

  /// Creates a store with a budget of `budget` bytes.
  pub fn new(budget: u64) -> Self {
    Self {
      state: Arc::new(Mutex::new(ContentStoreState::new(budget))),
    }
  }

  /// Creates a holder without content.
  pub fn hold(&self) -> ContentHold {
    ContentHold::new(self.clone(), self.lock().add_holder())
  }

  /// Returns the bytes stored for all holders together.
  pub fn get_held_bytes(&self) -> u64 {
    self.lock().get_held_bytes()
  }

  /// Locks the state, ignoring poison: every change completes under the lock.
  pub(crate) fn lock(&self) -> MutexGuard<'_, ContentStoreState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Default for ContentStore {
  fn default() -> Self {
    Self::new(Self::BUDGET)
  }
}
