use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_job::parallel::ThreadPool;

use crate::session::scopes::session_bindings::SessionBindings;
use crate::session::{SessionId, SessionRelease, SessionScope};

/// Scope of each opening, with every domain's sessions, so releasing a scope closes its openings in all domains. Clones
/// share the bindings.
///
/// An opening is bound before it opens, so every handle belongs to a scope. A scope is released when its tool closes,
/// its window closes, or a page reports which scopes are still live. A page load alone releases nothing.
#[derive(Clone, Default)]
pub struct SessionScopes {
  bindings: SessionBindings,
  sessions: Arc<Mutex<Vec<Arc<dyn SessionRelease>>>>,
}

impl SessionScopes {
  /// Creates the scopes of an application, dropping closed values on `pool` because a whole level takes a while to
  /// drop. The default ones, used in tests, drop them in place.
  pub fn new(pool: Arc<ThreadPool>) -> Self {
    Self {
      bindings: SessionBindings::new(pool),
      sessions: Arc::default(),
    }
  }

  /// Registers `session`, so a released scope closes its openings.
  pub(crate) fn register(&self, session: impl SessionRelease + 'static) {
    self.lock().push(Arc::new(session));
  }

  /// Returns the shared bindings, which hold no session.
  pub(crate) fn get_bindings(&self) -> SessionBindings {
    self.bindings.clone()
  }

  /// Binds an opening to `scope`. Call it before the open, so a scope released meanwhile closes the opening.
  pub fn bind(&self, id: SessionId, scope: SessionScope) {
    self.bindings.bind(id, scope);
  }

  /// Returns the openings bound to `scope`, in no particular order.
  pub fn list(&self, scope: &SessionScope) -> Vec<SessionId> {
    self.bindings.list(scope)
  }

  /// Closes every opening bound to `scope` and returns their number.
  pub fn release(&self, scope: &SessionScope) -> usize {
    self.release_where(|bound| bound == scope)
  }

  /// Closes every opening of `window` whose scope is not in `live`, and returns their number. It cleans up after a page
  /// load.
  pub fn retain(&self, window: &str, live: &[SessionScope]) -> usize {
    self.release_where(|bound| bound.window == window && !live.contains(bound))
  }

  /// Closes every opening of a closed window and returns their number.
  pub fn release_window(&self, window: &str) -> usize {
    self.release_where(|bound| bound.window == window)
  }

  /// Unbinds the openings whose scope matches `is_released`, closes them in every session and returns their number.
  ///
  /// They are unbound first, so an open that reserves its handle afterwards sees it and gives up.
  fn release_where(&self, is_released: impl Fn(&SessionScope) -> bool) -> usize {
    let ids: Vec<SessionId> = self.bindings.take_where(is_released);

    if !ids.is_empty() {
      // Copied out, so no session closes a handle under the registry's lock.
      let sessions: Vec<Arc<dyn SessionRelease>> = self.lock().clone();

      for session in &sessions {
        session.release(&ids);
      }
    }

    ids.len()
  }

  /// Locks the registry, ignoring poison: a session is only added whole.
  fn lock(&self) -> MutexGuard<'_, Vec<Arc<dyn SessionRelease>>> {
    self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
