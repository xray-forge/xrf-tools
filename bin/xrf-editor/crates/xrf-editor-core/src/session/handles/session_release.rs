use crate::session::SessionId;

/// Sessions of a domain that a released scope closes.
pub(crate) trait SessionRelease: Send + Sync {
  /// Closes the openings of `ids` it holds, committed or pending, and ignores the others.
  fn release(&self, ids: &[SessionId]);
}
