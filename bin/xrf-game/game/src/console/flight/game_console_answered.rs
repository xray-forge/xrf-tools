use xrf_game_console::ConsoleAnswer;

use crate::console::flight::game_console_ticket::GameConsoleTicket;

/// Agent console answer waiting for the control endpoint to take it by ticket.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleAnswered {
  pub ticket: GameConsoleTicket,
  pub answer: ConsoleAnswer,
}
