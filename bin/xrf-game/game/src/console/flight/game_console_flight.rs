use xrf_game_console::ConsoleReply;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_ticket::GameConsoleTicket;

/// Console line run but not yet shown: text, asker and reply.
#[derive(Debug)]
pub(crate) struct GameConsoleFlight {
  pub ticket: GameConsoleTicket,
  pub text: String,
  pub asker: GameConsoleAsker,
  pub reply: ConsoleReply,
  /// Whether an agent's answer was already handed over.
  pub is_handed: bool,
}
