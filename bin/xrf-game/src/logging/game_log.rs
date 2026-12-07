use std::path::PathBuf;
use std::sync::Arc;

use xrf_logging::{LogLevels, LogTail, LogWatches};

/// Installed game logger handles: the console's tail, run-time levels, the control endpoint's watches and the run's log
/// file.
pub struct GameLog {
  pub tail: Arc<LogTail>,
  pub levels: Arc<LogLevels>,
  pub watches: Arc<LogWatches>,
  /// The run's log file; `None` when the run logs to the console alone.
  pub file: Option<PathBuf>,
}
