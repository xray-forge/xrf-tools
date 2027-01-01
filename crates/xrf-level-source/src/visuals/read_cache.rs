use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_job::PoolOnceLock;

/// Slot of one value: empty until read, then the value or its failure. A pool worker waiting on it keeps running pool
/// jobs.
type Cell<V> = Arc<PoolOnceLock<XrfResult<V>>>;

/// Values that are each read once, on the first request for their key.
pub(crate) struct ReadCache<K, V> {
  cells: Mutex<HashMap<K, Cell<V>>>,
}

impl<K: Clone + Eq + Hash, V: Clone + Send + Sync> ReadCache<K, V> {
  /// Returns the value of `key`, read by `read` on first request; concurrent requests wait for that read.
  ///
  /// # Errors
  ///
  /// Returns the read error, repeated on later requests.
  pub(crate) fn get_or_read(&self, key: K, read: impl FnOnce() -> XrfResult<V> + Send) -> XrfResult<V> {
    // Each value has its own lock and a small build, so a pool for each would cost more than it saves.
    let cell: Cell<V> = Arc::clone(
      self
        .lock()
        .entry(key)
        .or_insert_with(|| Arc::new(PoolOnceLock::single_threaded())),
    );

    cell.get_or_init(read).clone()
  }

  /// Returns the value of `key` or the error of its read, or `None` when it is not read yet.
  pub(crate) fn find(&self, key: &K) -> Option<XrfResult<V>> {
    self.lock().get(key)?.get().cloned()
  }

  /// Returns a cache of the values read so far, which later reads into this one do not reach.
  pub(crate) fn to_detached(&self) -> Self {
    let cells: HashMap<K, Cell<V>> = self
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
  fn lock(&self) -> MutexGuard<'_, HashMap<K, Cell<V>>> {
    self.cells.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl<K, V> Default for ReadCache<K, V> {
  fn default() -> Self {
    Self {
      cells: Mutex::new(HashMap::new()),
    }
  }
}
