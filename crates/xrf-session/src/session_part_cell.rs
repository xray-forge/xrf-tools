use std::sync::OnceLock;

use xrf_job::PoolOnceLock;

use crate::session_part::SessionPart;

/// Part value, empty until built.
pub(crate) enum SessionPartCell<V> {
  Plain(OnceLock<V>),
  Pooled(PoolOnceLock<V>),
}

impl<V> SessionPartCell<V> {
  /// Creates an empty cell part `K` builds in.
  pub(crate) fn new<K: SessionPart<Value = V>>() -> Self {
    if K::IS_POOLED {
      Self::Pooled(PoolOnceLock::new())
    } else {
      Self::Plain(OnceLock::new())
    }
  }

  /// Creates a cell holding `value`. It is never built, so even a pooled part's takes a plain cell rather than a thread
  /// to fill it on.
  pub(crate) fn of(value: V) -> Self {
    Self::Plain(OnceLock::from(value))
  }

  pub(crate) fn get(&self) -> Option<&V> {
    match self {
      Self::Plain(cell) => cell.get(),
      Self::Pooled(cell) => cell.get(),
    }
  }
}

impl<V: Clone + Send> SessionPartCell<V> {
  pub(crate) fn get_or_init(&self, build: impl FnOnce() -> V + Send) -> V {
    match self {
      Self::Plain(cell) => cell.get_or_init(build).clone(),
      Self::Pooled(cell) => cell.get_or_init(build).clone(),
    }
  }
}
