use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use rayon::ThreadPool;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use xrf_collections::{BTreeMap, BTreeSet};

/// Cache of values read once each by name through one shared read, which can also run ahead on a thread pool.
///
/// A value needed before its read ahead ends is read again at once on the calling thread. Reads ahead change only how
/// long a caller waits, never a value or a count, so the read must return the same value for a name every time.
pub struct ReadAhead<V> {
  read: Arc<dyn Fn(&str) -> V + Send + Sync>,
  /// Pool for reads ahead; `None` disables them.
  pool: Option<Arc<ThreadPool>>,
  /// Values needed so far.
  values: BTreeMap<String, V>,
  /// Reads ahead not yet needed, finished or not; each sends one value.
  pending: BTreeMap<String, Receiver<V>>,
}

impl<V: Send + 'static> ReadAhead<V> {
  /// Creates an empty cache over `read`, without a pool.
  pub fn new(read: impl Fn(&str) -> V + Send + Sync + 'static) -> Self {
    Self {
      read: Arc::new(read),
      pool: None,
      values: BTreeMap::new(),
      pending: BTreeMap::new(),
    }
  }

  /// Sets the pool that reads ahead run on.
  #[must_use]
  pub fn with_pool(mut self, pool: Arc<ThreadPool>) -> Self {
    self.pool = Some(pool);
    self
  }

  /// Returns the value of `name`: the kept one, a finished read ahead, or one read now on this thread.
  pub fn find_or_read(&mut self, name: &str) -> &V {
    if !self.values.contains_key(name) {
      let ahead: Option<V> = self.pending.remove(name).and_then(|answer| answer.try_recv().ok());
      let value: V = ahead.unwrap_or_else(|| (self.read)(name));

      self.values.insert(String::from(name), value);
    }

    &self.values[name]
  }

  /// Starts a read on the pool for each name that is neither kept nor being read; does nothing without a pool.
  pub fn read_ahead<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
    let Some(pool) = &self.pool else {
      return;
    };

    for name in names {
      if self.values.contains_key(name) || self.pending.contains_key(name) {
        continue;
      }

      let (answer, answered) = mpsc::sync_channel::<V>(1);
      let read: Arc<dyn Fn(&str) -> V + Send + Sync> = Arc::clone(&self.read);
      let owned: String = String::from(name);

      pool.spawn(move || {
        // Fails when the caller read the value itself and dropped the receiver.
        let _ = answer.send(read(&owned));
      });
      self.pending.insert(String::from(name), answered);
    }
  }

  /// Reads all names not yet kept in parallel on the installed pool, and waits for them.
  pub fn read_all<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
    let unread: BTreeSet<&str> = names
      .into_iter()
      .filter(|name| !self.values.contains_key(*name))
      .collect();
    let read: &(dyn Fn(&str) -> V + Send + Sync) = &*self.read;
    let values: Vec<(String, V)> = unread
      .into_par_iter()
      .map(|name| (String::from(name), read(name)))
      .collect();

    for (name, _) in &values {
      self.pending.remove(name);
    }

    self.values.extend(values);
  }

  /// Drops every value and read ahead, keeping the read and the pool. The result of a running read ahead is discarded.
  pub fn clear(&mut self) {
    self.values.clear();
    self.pending.clear();
  }

  /// Replaces the read and clears the cache as [`Self::clear`] does, keeping the pool.
  pub fn set_read(&mut self, read: impl Fn(&str) -> V + Send + Sync + 'static) {
    self.read = Arc::new(read);
    self.clear();
  }

  /// Returns the values needed so far, in name order.
  pub fn values(&self) -> impl Iterator<Item = &V> {
    self.values.values()
  }

  /// Returns the number of values needed so far.
  pub fn len(&self) -> usize {
    self.values.len()
  }

  /// Returns whether no value was needed yet.
  pub fn is_empty(&self) -> bool {
    self.values.is_empty()
  }

  /// Returns the number of reads ahead not yet needed, finished or not.
  pub fn count_pending(&self) -> usize {
    self.pending.len()
  }
}

impl<V> Debug for ReadAhead<V> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ReadAhead")
      .field("values", &self.values.len())
      .field("pending", &self.pending.len())
      .field("pool", &self.pool.is_some())
      .finish_non_exhaustive()
  }
}
