use xrf_game_console::ConsoleReply;

use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_source::GameConsoleSource;

/// Console line that ran but is not shown yet.
#[derive(Debug)]
pub(crate) struct GameConsoleFlight {
  pub(crate) request_id: GameConsoleRequestId,
  pub(crate) text: String,
  pub(crate) source: GameConsoleSource,
  pub(crate) reply: ConsoleReply,
  /// Whether the agent's answer was already passed on.
  pub(crate) is_handed: bool,
}
