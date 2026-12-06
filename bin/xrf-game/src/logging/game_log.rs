use std::sync::Arc;

use xrf_logging::{LogLevels, LogTail, LogWatches};

/// Installed game logger handles: the console's tail, run-time levels and the control endpoint's watches.
pub struct GameLog {
  pub tail: Arc<LogTail>,
  pub levels: Arc<LogLevels>,
  pub watches: Arc<LogWatches>,
}
