use crate::session::SessionId;

/// Function called with each closed session.
pub(super) type SessionCloseListener = dyn Fn(SessionId) + Send + Sync;
