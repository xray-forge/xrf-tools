use std::sync::Arc;

use xrf_collections::HashMap;

use crate::session::handles::session_close_listener::SessionCloseListener;
use crate::session::{Session, SessionId};

/// State shared by every clone of `Sessions`: the handles, the template of a new one, and the order of their commits.
pub(super) struct SessionsState<T> {
  /// Empty session a new handle is copied from, with the derivation and view parts.
  pub template: Session<T>,
  pub handles: HashMap<SessionId, Session<T>>,
  /// Sequence number of each handle's last committed open, so a restore finds the newest.
  pub committed: HashMap<SessionId, u64>,
  pub sequence: u64,
  pub close_listener: Option<Arc<SessionCloseListener>>,
}

impl<T> SessionsState<T> {
  pub(super) fn new(template: Session<T>) -> Self {
    Self {
      template,
      handles: HashMap::new(),
      committed: HashMap::new(),
      sequence: 0,
      close_listener: None,
    }
  }
}
