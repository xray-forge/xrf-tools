use std::sync::Arc;

use xrf_logging::{LogLevels, LogTail, LogWatches};

/// What the game holds of its logger once installed: the tail its console shows records from, the levels its console
/// sets while it runs, and the watches the control endpoint arms to wait for a record.
pub struct GameLog {
  pub tail: Arc<LogTail>,
  pub levels: Arc<LogLevels>,
  pub watches: Arc<LogWatches>,
}
