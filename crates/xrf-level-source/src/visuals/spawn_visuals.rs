use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_job::PoolOnceLock;

use crate::visuals::SpawnVisual;
use crate::visuals::spawn_visual_key::SpawnVisualKey;

/// Slot of one visual: empty until read, then the visual or its failure. A pool worker waiting on it keeps running pool
/// jobs.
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

  /// Returns the visual of `key`, read by `read` on first request; concurrent requests wait for that read.
  ///
  /// # Errors
  ///
  /// Returns the read error, repeated on later requests.
  pub(crate) fn get_or_read(
    &self,
    key: SpawnVisualKey,
    read: impl FnOnce() -> XrfResult<Arc<SpawnVisual>> + Send,
  ) -> XrfResult<Arc<SpawnVisual>> {
    // Each visual has its own lock and a small build, so a pool for each would cost more than it saves.
    let cell: Cell = Arc::clone(
      self
        .lock()
        .entry(key)
        .or_insert_with(|| Arc::new(PoolOnceLock::single_threaded())),
    );

    cell.get_or_init(read).clone()
  }

  /// Returns a cache of the visuals read so far, which later reads into this one do not reach.
  pub fn to_detached(&self) -> Self {
    let cells: HashMap<SpawnVisualKey, Cell> = self
      .lock()
      .iter()
      .filter(|(_, cell)| cell.get().is_some())
      .map(|(key, cell)| (key.clone(), Arc::clone(cell)))
      .collect();

    Self {
      cells: Mutex::new(cells),
    }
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
