use std::sync::{Arc, Weak};

use crate::session::{SessionId, SessionSnapshot};

/// State a session keeps under its lock.
pub(crate) struct SessionState<T> {
  /// Opening that may publish, with its reservation token. A commit matches the handle and a give-up matches the token,
  /// so an abandoned open cannot release a later one.
  pub(crate) opening: Option<(SessionId, u64)>,
  /// Number of reservations made so far, which numbers the next token.
  pub(crate) reservations: u64,
  pub(crate) opened: Option<Arc<SessionSnapshot<T>>>,
  /// Snapshot a deferred derivation is reading, so another commit does not start a second one.
  pub(crate) deriving: Option<Arc<SessionSnapshot<T>>>,
  /// Snapshot already reported stale, so it is reported only once until it is replaced. The reference is weak, so a
  /// replaced snapshot is freed.
  pub(crate) stale: Weak<SessionSnapshot<T>>,
}
