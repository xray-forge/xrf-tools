use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::state::game_state_check_command::GameStateCheckCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands checking the game's state as saves will hold it.
pub(crate) struct GameStateCommands;

impl GameStateCommands {
  /// Registers state commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameStateCheckCommand>());
  }
}
