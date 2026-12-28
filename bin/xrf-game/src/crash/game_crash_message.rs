use serde::{Deserialize, Serialize};

use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_event::GameCrashEvent;

/// Message of a run to its crash monitor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct GameCrashMessage {
  /// Facts of the run as the event found them.
  pub(crate) context: GameCrashContext,
  pub(crate) event: GameCrashEvent,
}
