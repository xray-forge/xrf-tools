use std::sync::Arc;

use xrf_job::parallel::ThreadPool;

use crate::session::opening::SessionDerive;

/// Derivation of a session's value after a commit changed its inputs, by where it runs.
pub(crate) enum SessionDerivation<T> {
  /// Runs inside the commit, on the committing thread, so a read after the commit returns the new value.
  Inline(Arc<SessionDerive<T>>),
  /// Runs on `pool`, for a derivation too slow to delay a save. The commit reports the session `Deriving`, and the
  /// derived snapshot is announced later.
  Deferred {
    derive: Arc<SessionDerive<T>>,
    pool: Arc<ThreadPool>,
  },
}

impl<T> Clone for SessionDerivation<T> {
  fn clone(&self) -> Self {
    match self {
      Self::Inline(derive) => Self::Inline(Arc::clone(derive)),
      Self::Deferred { derive, pool } => Self::Deferred {
        derive: Arc::clone(derive),
        pool: Arc::clone(pool),
      },
    }
  }
}
