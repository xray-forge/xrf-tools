use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::state::game_export_configs_command::GameExportConfigsCommand;
use crate::console::commands::state::game_state_check_command::GameStateCheckCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands checking the game's state as saves will hold it and the values it was started with.
pub(crate) struct GameStateCommands;

impl GameStateCommands {
  /// Registers state commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameStateCheckCommand>());
    registry.register(ConsoleCommand::of::<GameExportConfigsCommand>());
  }
}
