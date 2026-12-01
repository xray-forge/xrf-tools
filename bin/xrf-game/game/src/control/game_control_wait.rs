use std::time::Instant;

use serde_json::Value;
use xrf_game_console::Pending;

use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_wait::GameWait;

/// A request the control endpoint answers once what it asked comes, polled each frame and never waited on: a console
/// line awaiting its answer by its ticket, a read awaiting the loop's or a capture awaiting the screenshot writer's, or
/// a wait awaiting its goal. Each has a deadline it fails at by its reason, so a loop that hangs without stopping holds
/// none of them past it.
#[derive(Debug)]
pub(crate) enum GameControlWait {
  /// A console line run as the agent's, answered with its lines.
  Console {
    /// The request's id.
    id: String,
    /// The line's ticket among the console's flights.
    ticket: GameConsoleTicket,
    /// When it fails unanswered.
    deadline: Instant,
  },
  /// A read of the loop answered with its JSON, or a capture handed to the screenshot writer answered once its file is
  /// written, so the agent reads the file next; each with its deadline.
  Answer {
    /// The request's id.
    id: String,
    /// The JSON, or why there is none, awaited until its deadline.
    pending: Pending<Result<Value, String>>,
  },
  /// A wait for a goal, with its own timeout.
  Wait(GameWait),
}

impl GameControlWait {
  /// The request's id, which its answer carries.
  pub(crate) fn get_id(&self) -> &str {
    match self {
      Self::Console { id, .. } | Self::Answer { id, .. } => id,
      Self::Wait(wait) => &wait.id,
    }
  }

  /// When it fails unanswered, none where it waits as long as its answer can come.
  pub(crate) fn get_deadline(&self) -> Option<Instant> {
    match self {
      Self::Console { deadline, .. } => Some(*deadline),
      Self::Answer { pending, .. } => pending.get_deadline(),
      Self::Wait(wait) => Some(wait.deadline),
    }
  }

  /// The console line whose answer it still awaits, none where it awaits none.
  pub(crate) fn get_ticket(&self) -> Option<GameConsoleTicket> {
    match self {
      Self::Console { ticket, .. } => Some(*ticket),
      Self::Wait(wait) => wait.console,
      Self::Answer { .. } => None,
    }
  }
}
