use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_error::XrfResult;
use xrf_job::PoolOnceLock;

use crate::visuals::SpawnVisual;
use crate::visuals::spawn_visual_key::SpawnVisualKey;

/// One visual's slot: empty until read, then the visual or its failure. The renderer's loaders are pool workers, so one
/// waiting on another's read keeps working the pool rather than blocking it.
type Cell = Arc<PoolOnceLock<XrfResult<Arc<SpawnVisual>>>>;

/// A session's spawned visuals, each read on first ask and kept, by name and the motion posing it: one visual posed by
/// two motions is two.
pub struct SpawnVisuals {
  cells: Mutex<HashMap<SpawnVisualKey, Cell>>,
}

impl SpawnVisuals {
  pub fn new() -> Self {
    Self {
      cells: Mutex::new(HashMap::new()),
    }
  }

  /// The visual `key` names, read by `read` on first ask; a concurrent ask waits for that read.
  ///
  /// # Errors
  ///
  /// Returns why the visual cannot be read, as every later ask does too.
  pub(crate) fn get_or_read(
    &self,
    key: SpawnVisualKey,
    read: impl FnOnce() -> XrfResult<Arc<SpawnVisual>> + Send,
  ) -> XrfResult<Arc<SpawnVisual>> {
    let cell: Cell = Arc::clone(self.lock().entry(key).or_default());

    cell.get_or_init(read).clone()
  }

  /// The cells, whole even after a panic: the lock guards only inserting an empty cell.
  fn lock(&self) -> MutexGuard<'_, HashMap<SpawnVisualKey, Cell>> {
    self.cells.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Default for SpawnVisuals {
  fn default() -> Self {
    Self::new()
  }
}
