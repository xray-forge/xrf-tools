use std::time::Instant;

use serde_json::Value;
use xrf_game_console::Pending;
use xrf_game_presentation::GameConsoleRequestId;

use crate::control::game_wait::GameWait;

/// Request awaiting its answer, polled each frame until its deadline.
#[derive(Debug)]
pub(crate) enum GameControlWait {
  /// Agent's console line, answered with its lines.
  Console {
    /// Request id.
    id: String,
    /// Id of the line's pending console answer.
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

  /// Returns the deadline, or `None` when the wait has none.
  pub(crate) fn get_deadline(&self) -> Option<Instant> {
    match self {
      Self::Console { deadline, .. } => Some(*deadline),
      Self::Answer { pending, .. } => pending.get_deadline(),
      Self::Wait(wait) => Some(wait.deadline),
    }
  }

  /// Returns the id of the console answer still awaited, if any.
  pub(crate) fn get_request_id(&self) -> Option<GameConsoleRequestId> {
    match self {
      Self::Console { request_id, .. } => Some(*request_id),
      Self::Wait(wait) => wait.console,
      Self::Answer { .. } => None,
    }
  }
}
