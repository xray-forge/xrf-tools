use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::log::game_log_level_command::GameLogLevelCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the log's level at run time. They are not recorded.
pub(crate) struct GameLogCommands;

impl GameLogCommands {
  /// Name of the log command group.
  pub(crate) const LOG: &'static str = "log";

  /// Registers log commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameLogLevelCommand>());
  }
}
