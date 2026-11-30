use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_read_pending::GameReadPending;
use crate::control::game_wait::GameWait;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;

/// A request the control endpoint answers once what it asked comes, polled each frame and never waited on: a console
/// line awaiting its answer by its ticket, a read awaiting the loop's, a capture awaiting the screenshot writer's, or a
/// wait awaiting its goal. Each has a deadline
/// it fails at by its reason, so a loop that hangs without stopping holds none of them past it.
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
  /// A read of the loop, answered with its JSON.
  Read {
    /// The request's id.
    id: String,
    /// The loop's reply, awaited.
    pending: GameReadPending,
    /// When it fails unanswered.
    deadline: Instant,
  },
  /// A capture handed to the screenshot writer, answered once its file is written, so the agent reads the file next.
  Capture {
    /// The request's id.
    id: String,
    /// The writer's answer, awaited.
    answer: Receiver<GameScreenshotAnswer>,
    /// When it fails unanswered.
    deadline: Instant,
  },
  /// A wait for a goal, with its own timeout.
  Wait(GameWait),
}

impl GameControlWait {
  /// The request's id, which its answer carries.
  pub(crate) fn get_id(&self) -> &str {
    match self {
      Self::Console { id, .. } | Self::Read { id, .. } | Self::Capture { id, .. } => id,
      Self::Wait(wait) => &wait.id,
    }
  }

  /// When it fails unanswered.
  pub(crate) fn get_deadline(&self) -> Instant {
    match self {
      Self::Console { deadline, .. } | Self::Read { deadline, .. } | Self::Capture { deadline, .. } => *deadline,
      Self::Wait(wait) => wait.deadline,
    }
  }

  /// The console line whose answer it still awaits, none where it awaits none.
  pub(crate) fn get_ticket(&self) -> Option<GameConsoleTicket> {
    match self {
      Self::Console { ticket, .. } => Some(*ticket),
      Self::Wait(wait) => wait.console,
      Self::Read { .. } | Self::Capture { .. } => None,
    }
  }
}
