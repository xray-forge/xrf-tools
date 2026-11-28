use std::sync::mpsc::Receiver;

use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::state::game_status::GameStatus;

/// A request the control endpoint answers once what it asked comes, polled each frame and never waited on: a console
/// line awaiting its answer by its ticket, or a status awaiting the loop's read.
#[derive(Debug)]
pub(crate) enum GameControlWait {
  Console { id: String, ticket: GameConsoleTicket },
  Status { id: String, status: Receiver<GameStatus> },
}

impl GameControlWait {
  /// The request's id, which its answer carries.
  pub(crate) fn get_id(&self) -> &str {
    match self {
      Self::Console { id, .. } | Self::Status { id, .. } => id,
    }
  }
}
