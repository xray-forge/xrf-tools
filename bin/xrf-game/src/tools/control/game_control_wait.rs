use std::time::Instant;

use serde_json::Value;
use xrf_game_console::Pending;

use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::tools::control::game_wait::GameWait;

/// Request awaiting its answer, polled each frame: a console line by request id, a loop read, a capture, or a goal
/// wait. Each fails at its deadline, so a hung loop never holds it longer.
#[derive(Debug)]
pub(crate) enum GameControlWait {
  /// Agent console line, answered with its lines.
  Console {
    /// Request id.
    id: String,
    /// Line request id among the console flights.
    request_id: GameConsoleRequestId,
    /// Deadline.
    deadline: Instant,
  },
  /// Loop read answered with JSON, or capture answered once its file is written.
  Answer {
    /// Request id.
    id: String,
    /// Pending JSON or failure reason.
    pending: Pending<Result<Value, String>>,
  },
  /// Goal wait with its own timeout.
  Wait(GameWait),
}

impl GameControlWait {
  /// Returns the request id.
  pub(crate) fn get_id(&self) -> &str {
    match self {
      Self::Console { id, .. } | Self::Answer { id, .. } => id,
      Self::Wait(wait) => &wait.id,
    }
  }

  /// Returns the deadline, `None` when it waits as long as an answer can come.
  pub(crate) fn get_deadline(&self) -> Option<Instant> {
    match self {
      Self::Console { deadline, .. } => Some(*deadline),
      Self::Answer { pending, .. } => pending.get_deadline(),
      Self::Wait(wait) => Some(wait.deadline),
    }
  }

  /// Returns the request id of the console line still awaited, if any.
  pub(crate) fn get_request_id(&self) -> Option<GameConsoleRequestId> {
    match self {
      Self::Console { request_id, .. } => Some(*request_id),
      Self::Wait(wait) => wait.console,
      Self::Answer { .. } => None,
    }
  }
}
