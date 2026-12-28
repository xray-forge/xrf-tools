use serde::{Deserialize, Serialize};

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_freeze::GameFreeze;

/// State of a run as it tells its crash monitor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum GameCrashEvent {
  /// The run goes on.
  Running,
  /// The run froze. Its dump is asked for next.
  Frozen(GameFreeze),
  /// The freeze that lasts took another thread. No dump follows.
  Spread(GameFreeze),
  /// The run went on after a freeze, having stood still for `seconds` in all.
  Unfrozen { seconds: u32 },
  /// First panic of the process, as logged. The run may survive it.
  Panicked(String),
  /// The run ended by a cause that its crash report tells.
  Stopped(GameCrashCause),
  /// The run ended well, so nothing is reported.
  Ended,
}
