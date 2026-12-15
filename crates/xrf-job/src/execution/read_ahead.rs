use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use rayon::ThreadPool;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

/// Values read once each by name through one shared read, kept for the cache's life. Reads asked for ahead run on a
/// thread pool while the asker goes on, their answers waiting until a value is needed; a value needed before its read
/// ahead ends is read again at once on the needing thread. What a caller gets, and everything the cache tells of
/// itself, follows from the calls made alone, never from when or whether a read ahead ran: only how long a need
/// waits does. The read must give the same value for a name every time, as reading an unchanging file does.
pub struct ReadAhead<V> {
  read: Arc<dyn Fn(&str) -> V + Send + Sync>,
  /// Where reads ahead run; `None` reads nothing ahead.
  pool: Option<Arc<ThreadPool>>,
  /// Values needed, kept.
  values: BTreeMap<String, V>,
  /// Reads ahead started and not yet needed, each answering once, ended or not.
  pending: BTreeMap<String, Receiver<V>>,
}

impl<V: Send + 'static> ReadAhead<V> {
  /// An empty cache reading through `read`, reading nothing ahead until given a pool.
  pub fn new(read: impl Fn(&str) -> V + Send + Sync + 'static) -> Self {
    Self {
      read: Arc::new(read),
      pool: None,
      values: BTreeMap::new(),
      pending: BTreeMap::new(),
    }
  }

  /// The same cache reading ahead on `pool`.
  #[must_use]
  pub fn with_pool(mut self, pool: Arc<ThreadPool>) -> Self {
    self.pool = Some(pool);
    self
  }

  /// Returns the value of `name`: kept, else its read ahead's when that has ended, else read now on this thread.
  pub fn find_or_read(&mut self, name: &str) -> &V {
    if !self.values.contains_key(name) {
      let ahead: Option<V> = self.pending.remove(name).and_then(|answer| answer.try_recv().ok());
      let value: V = ahead.unwrap_or_else(|| (self.read)(name));

      self.values.insert(String::from(name), value);
    }

    &self.values[name]
  }

  /// Starts a read on the pool for each of `names` neither kept nor being read; without a pool it reads nothing.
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
        // The asker may have read it itself and dropped the answer: nothing waits then.
        let _ = answer.send(read(&owned));
      });
      self.pending.insert(String::from(name), answered);
    }
  }

  /// Reads each of `names` not yet kept at once on the pool installed around the caller, waiting for every one, as a
  /// game opens with what it needs first known.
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

  /// Forgets every value kept and every read ahead started, keeping the read and the pool, so the cache holds what a
  /// new one over the same read holds. A read ahead still running ends with no one waiting for its answer.
  pub fn clear(&mut self) {
    self.values.clear();
    self.pending.clear();
  }

  /// Reads through `read` from here, forgetting every value kept and every read ahead started through the read before
  /// and keeping the pool, so the cache holds what a new one over `read` holds. A read ahead still running ends with
  /// no one waiting for its answer.
  pub fn set_read(&mut self, read: impl Fn(&str) -> V + Send + Sync + 'static) {
    self.read = Arc::new(read);
    self.clear();
  }

  /// Returns every value needed, in name order.
  pub fn values(&self) -> impl Iterator<Item = &V> {
    self.values.values()
  }

  /// Returns how many values were needed.
  pub fn len(&self) -> usize {
    self.values.len()
  }

  /// Whether no value was needed.
  pub fn is_empty(&self) -> bool {
    self.values.is_empty()
  }

  /// Returns how many reads ahead were started and not yet needed, ended or not.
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
