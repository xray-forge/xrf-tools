use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_read_pending::GameReadPending;
use crate::control::game_wait::GameWait;

/// A request the control endpoint answers once what it asked comes, polled each frame and never waited on: a console
/// line awaiting its answer by its ticket, a read awaiting the loop's, or a wait awaiting its goal.
#[derive(Debug)]
pub(crate) enum GameControlWait {
  Console { id: String, ticket: GameConsoleTicket },
  Read { id: String, pending: GameReadPending },
  Wait(GameWait),
}

impl GameControlWait {
  /// The request's id, which its answer carries.
  pub(crate) fn get_id(&self) -> &str {
    match self {
      Self::Console { id, .. } | Self::Read { id, .. } => id,
      Self::Wait(wait) => &wait.id,
    }
  }
}
