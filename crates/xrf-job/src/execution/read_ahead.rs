use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use rayon::ThreadPool;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

/// Values read once each by name through one shared read, kept for the cache's life. Reads asked for ahead run on a
/// thread pool while the asker goes on; a value needed before its read ahead ends is read again at once on the
/// needing thread, so what a caller gets never depends on when or whether a read ahead ran, only how long it waits.
/// The read must give the same value for a name every time, as reading an unchanging file does.
pub struct ReadAhead<V> {
  read: Arc<dyn Fn(&str) -> V + Send + Sync>,
  /// Where reads ahead run; `None` reads nothing ahead.
  pool: Option<Arc<ThreadPool>>,
  values: BTreeMap<String, V>,
  /// Reads ahead not yet taken, each answering once.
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

  /// Returns the value of `name` if it was taken, a read ahead not yet counting.
  pub fn get(&self, name: &str) -> Option<&V> {
    self.values.get(name)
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

  /// Starts a read on the pool for each of `names` neither kept nor being read, and takes the reads ahead that ended;
  /// without a pool it reads nothing.
  pub fn read_ahead<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
    self.take_ended();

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

  /// Returns every value taken, in name order.
  pub fn values(&self) -> impl Iterator<Item = &V> {
    self.values.values()
  }

  /// Returns how many values were taken.
  pub fn len(&self) -> usize {
    self.values.len()
  }

  /// Whether no value was taken.
  pub fn is_empty(&self) -> bool {
    self.values.is_empty()
  }

  /// Returns how many reads ahead were started and not yet taken.
  pub fn count_pending(&self) -> usize {
    self.pending.len()
  }

  /// Keeps the value of every read ahead that ended, and forgets one whose read died, so a later need reads it again.
  fn take_ended(&mut self) {
    let mut ended: Vec<(String, V)> = Vec::new();

    self.pending.retain(|name, answer| match answer.try_recv() {
      Ok(value) => {
        ended.push((name.clone(), value));
        false
      }
      Err(TryRecvError::Empty) => true,
      Err(TryRecvError::Disconnected) => false,
    });

    self.values.extend(ended);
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
