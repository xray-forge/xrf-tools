use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::log::game_log_level_command::GameLogLevelCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the log, shown and set at run time over the process logger's levels the console holds. They
/// are not recorded.
pub(crate) struct GameLogCommands;

impl GameLogCommands {
  /// The log group's name: its verb shows and sets the log's level; its name alone lists it.
  pub(crate) const LOG: &'static str = "log";

  /// Registers log commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameLogLevelCommand>());
  }
}
