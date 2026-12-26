use std::sync::Arc;

use xrf_editor_core::session::SessionSnapshot;

/// Source of the native renderer that draws one snapshot of a session and can follow the session onto later ones.
pub(crate) trait ShownSource: Sized {
  /// Value of the session.
  type Value;

  /// Returns the snapshot this source draws.
  fn get_snapshot(&self) -> &Arc<SessionSnapshot<Self::Value>>;

  /// Creates a source drawing `next`, a later snapshot of the same session, with the resolved data that is still valid.
  fn follow(&self, next: Arc<SessionSnapshot<Self::Value>>) -> Self;
}
