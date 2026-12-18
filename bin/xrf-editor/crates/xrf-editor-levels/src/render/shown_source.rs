use std::sync::Arc;

use xrf_editor_core::session::SessionSnapshot;

/// A source the native renderer draws one snapshot of a session from, which follows its session onto later snapshots.
pub(crate) trait ShownSource: Sized {
  /// The value of the session it draws.
  type Value;

  /// The snapshot it draws.
  fn get_snapshot(&self) -> &Arc<SessionSnapshot<Self::Value>>;

  /// A source drawing `next`, a later snapshot of the same session, keeping what this one resolved that is still valid.
  fn follow(&self, next: Arc<SessionSnapshot<Self::Value>>) -> Self;
}
