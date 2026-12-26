use std::sync::OnceLock;

use xrf_job::PoolOnceLock;

use crate::session_part::SessionPart;
use crate::session_part_state::SessionPartState;

/// Part value, empty until built.
pub(crate) struct SessionPartCell<V> {
  lock: PartLock<V>,
  /// State reported while the lock is empty.
  empty_state: SessionPartState,
}

/// Lock a part's value is built in.
enum PartLock<V> {
  Plain(OnceLock<V>),
  Pooled(PoolOnceLock<V>),
}

impl<V> SessionPartCell<V> {
  /// Creates an empty cell for part `K`.
  pub(crate) fn new<K: SessionPart<Value = V>>() -> Self {
    Self {
      lock: PartLock::new::<K>(),
      empty_state: SessionPartState::Unbuilt,
    }
  }

  /// Creates an empty cell for part `K` whose value was dropped and can be built again.
  pub(crate) fn released<K: SessionPart<Value = V>>() -> Self {
    Self {
      lock: PartLock::new::<K>(),
      empty_state: SessionPartState::Released,
    }
  }

  /// Creates a cell holding `value`, always in a plain lock because nothing is left to build.
  pub(crate) fn of(value: V) -> Self {
    Self {
      lock: PartLock::Plain(OnceLock::from(value)),
      empty_state: SessionPartState::Unbuilt,
    }
  }

  pub(crate) fn get(&self) -> Option<&V> {
    match &self.lock {
      PartLock::Plain(lock) => lock.get(),
      PartLock::Pooled(lock) => lock.get(),
    }
  }

  pub(crate) fn get_state(&self) -> SessionPartState {
    match self.get() {
      Some(_) => SessionPartState::Built,
      None => self.empty_state,
    }
  }
}

impl<V: Clone + Send> SessionPartCell<V> {
  pub(crate) fn get_or_init(&self, build: impl FnOnce() -> V + Send) -> V {
    match &self.lock {
      PartLock::Plain(lock) => lock.get_or_init(build).clone(),
      PartLock::Pooled(lock) => lock.get_or_init(build).clone(),
    }
  }
}

impl<V> PartLock<V> {
  /// Creates the empty lock of part `K`.
  fn new<K: SessionPart<Value = V>>() -> Self {
    if K::IS_POOLED {
      Self::Pooled(PoolOnceLock::new())
    } else {
      Self::Plain(OnceLock::new())
    }
  }
}
