use serde::{Deserialize, Serialize};

use crate::crash::game_crash_cause::GameCrashCause;

/// State of a run as it tells its crash monitor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum GameCrashEvent {
  /// The run goes on.
  Running,
  /// First panic of the process, as logged. The run may survive it.
  Panicked(String),
  /// The run ended by a cause that its crash report tells.
  Stopped(GameCrashCause),
  /// The run ended well, so nothing is reported.
  Ended,
}
