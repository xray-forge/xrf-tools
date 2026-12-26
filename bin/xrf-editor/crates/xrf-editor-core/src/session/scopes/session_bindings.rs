use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_job::parallel::ThreadPool;

use crate::session::{SessionId, SessionScope};

/// Scope of each opening, with the pool closed values are dropped on. Clones share the bindings.
///
/// It is separate from the registry of sessions in `SessionScopes`, so a session never holds the registry that holds
/// it.
#[derive(Clone, Default)]
pub(crate) struct SessionBindings {
  bindings: Arc<Mutex<HashMap<SessionId, SessionScope>>>,
  /// Pool closed values are dropped on; without one they are dropped in place.
  pool: Option<Arc<ThreadPool>>,
}

impl SessionBindings {
  /// Creates empty bindings that drop closed values on `pool`.
  pub(crate) fn new(pool: Arc<ThreadPool>) -> Self {
    Self {
      bindings: Arc::default(),
      pool: Some(pool),
    }
  }

  pub(crate) fn bind(&self, id: SessionId, scope: SessionScope) {
    self.lock().insert(id, scope);
  }

  pub(crate) fn is_bound(&self, id: SessionId) -> bool {
    self.lock().contains_key(&id)
  }

  /// Removes the bindings of closed openings.
  pub(crate) fn unbind(&self, ids: &[SessionId]) {
    let mut bindings: MutexGuard<'_, HashMap<SessionId, SessionScope>> = self.lock();

    for id in ids {
      bindings.remove(id);
    }
  }

  /// Returns the openings bound to `scope`, in no particular order.
  pub(crate) fn list(&self, scope: &SessionScope) -> Vec<SessionId> {
    self
      .lock()
      .iter()
      .filter(|(_, bound)| *bound == scope)
      .map(|(id, _)| *id)
      .collect()
  }

  /// Unbinds the openings whose scope matches `is_released` and returns them.
  pub(crate) fn take_where(&self, is_released: impl Fn(&SessionScope) -> bool) -> Vec<SessionId> {
    let mut ids: Vec<SessionId> = Vec::new();

    self.lock().retain(|id, bound| {
      let is_kept: bool = !is_released(bound);

      if !is_kept {
        ids.push(*id);
      }

      is_kept
    });

    ids
  }

  /// Drops `held` on the pool, or in place without one.
  pub(crate) fn dispose(&self, held: impl Send + 'static) {
    match &self.pool {
      Some(pool) => pool.spawn(move || drop(held)),
      None => drop(held),
    }
  }

  /// Locks the bindings, ignoring poison: an entry is only added or removed whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<SessionId, SessionScope>> {
    self.bindings.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
