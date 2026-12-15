use xrf_game_console::ConsoleReply;

use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_source::GameConsoleSource;

/// Console line run but not yet shown: text, source and reply.
#[derive(Debug)]
pub(crate) struct GameConsoleFlight {
  pub request_id: GameConsoleRequestId,
  pub text: String,
  pub source: GameConsoleSource,
  pub reply: ConsoleReply,
  /// Whether an agent's answer was already handed over.
  pub is_handed: bool,
}
