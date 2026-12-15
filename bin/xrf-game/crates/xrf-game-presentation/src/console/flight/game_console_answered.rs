use xrf_game_console::ConsoleAnswer;

use crate::console::flight::game_console_request_id::GameConsoleRequestId;

/// Agent console answer waiting for the control endpoint to take it by request id.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleAnswered {
  pub(crate) request_id: GameConsoleRequestId,
  pub(crate) answer: ConsoleAnswer,
}
