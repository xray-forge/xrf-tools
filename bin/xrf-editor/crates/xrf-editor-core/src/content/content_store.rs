use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_units::BYTES_PER_MEGABYTE;

use crate::content::ContentHold;
use crate::content::content_store_state::ContentStoreState;

/// Bulk content the open documents' steps reach, such as a texture as read or an encode of it: each held once by its
/// bytes' key, under one budget for the application, the least recently reached let go first. A document holds through
/// a [`ContentHold`], which lets go what its steps no longer reach and, as it drops, all it held. A clone answers for the
/// same store.
#[derive(Clone)]
pub struct ContentStore {
  state: Arc<Mutex<ContentStoreState>>,
}

impl ContentStore {
  /// The most bytes held for the application. A 4096 texel square texture with its mip chain is 10.7 MiB in BC1,
  /// 21.3 MiB in BC2, BC3 or BC7 and 85.3 MiB uncompressed, so a reading of it and every encode weighed of it, 171 MiB
  /// with the cut-out BC1, fit several times over. At 8192 texels the encodes alone are 683 MiB, and an older reading is
  /// let go for them.
  pub const BUDGET: u64 = 1024 * BYTES_PER_MEGABYTE;

  /// A store holding at most `budget` bytes.
  pub fn new(budget: u64) -> Self {
    Self {
      state: Arc::new(Mutex::new(ContentStoreState::new(budget))),
    }
  }

  /// A new holder, holding nothing until it puts content.
  pub fn hold(&self) -> ContentHold {
    ContentHold::new(self.clone(), self.lock().add_holder())
  }

  /// The bytes held for every holder together.
  pub fn get_held_bytes(&self) -> u64 {
    self.lock().get_held_bytes()
  }

  /// What the store holds, whose every change completes under the lock, so a holder's panic leaves nothing half done to
  /// recover from.
  pub(crate) fn lock(&self) -> MutexGuard<'_, ContentStoreState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Default for ContentStore {
  fn default() -> Self {
    Self::new(Self::BUDGET)
  }
}
