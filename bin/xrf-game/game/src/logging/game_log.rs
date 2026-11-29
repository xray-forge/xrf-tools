use std::sync::Arc;

use xrf_logging::{LogLevels, LogTail};

/// What the game holds of its logger once installed: the tail its console shows records from, and the levels its
/// console sets while it runs.
pub struct GameLog {
  pub tail: Arc<LogTail>,
  pub levels: Arc<LogLevels>,
}
