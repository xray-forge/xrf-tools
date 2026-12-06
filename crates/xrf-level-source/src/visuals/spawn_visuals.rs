use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_error::XrfResult;
use xrf_job::PoolOnceLock;

use crate::visuals::SpawnVisual;
use crate::visuals::spawn_visual_key::SpawnVisualKey;

/// One visual's slot: empty until read, then the visual or its failure. Loaders are pool workers, so waiting on another
/// read keeps working the pool.
type Cell = Arc<PoolOnceLock<XrfResult<Arc<SpawnVisual>>>>;

/// Session cache of spawned visuals by name and posing motion; one visual posed by two motions is two entries.
pub struct SpawnVisuals {
  cells: Mutex<HashMap<SpawnVisualKey, Cell>>,
}

impl SpawnVisuals {
  pub fn new() -> Self {
    Self {
      cells: Mutex::new(HashMap::new()),
    }
  }

  /// Returns the visual `key` names, read by `read` on first request; concurrent requests wait for that read.
  ///
  /// # Errors
  ///
  /// Returns the invalid error, repeated on later requests.
  pub(crate) fn get_or_read(
    &self,
    key: SpawnVisualKey,
    read: impl FnOnce() -> XrfResult<Arc<SpawnVisual>> + Send,
  ) -> XrfResult<Arc<SpawnVisual>> {
    let cell: Cell = Arc::clone(self.lock().entry(key).or_default());

    cell.get_or_init(read).clone()
  }

  /// Locks the cells, ignoring poisoning since the lock only guards inserting empty cells.
  fn lock(&self) -> MutexGuard<'_, HashMap<SpawnVisualKey, Cell>> {
    self.cells.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Default for SpawnVisuals {
  fn default() -> Self {
    Self::new()
  }
}
