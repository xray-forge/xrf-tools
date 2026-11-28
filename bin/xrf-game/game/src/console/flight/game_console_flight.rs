use xrf_game_console::ConsoleReply;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_ticket::GameConsoleTicket;

/// One console line run and not yet shown: what was typed, who typed it, and its reply, answered or still awaited.
#[derive(Debug)]
pub(crate) struct GameConsoleFlight {
  pub ticket: GameConsoleTicket,
  pub text: String,
  pub asker: GameConsoleAsker,
  pub reply: ConsoleReply,
  /// Whether an agent's answer was handed over already, so it is handed once.
  pub is_handed: bool,
}
