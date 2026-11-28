use xrf_game_console::ConsoleAnswer;

use crate::console::flight::game_console_ticket::GameConsoleTicket;

/// An agent's console line answered, waiting for the control endpoint to take it by its ticket.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleAnswered {
  pub ticket: GameConsoleTicket,
  pub answer: ConsoleAnswer,
}
