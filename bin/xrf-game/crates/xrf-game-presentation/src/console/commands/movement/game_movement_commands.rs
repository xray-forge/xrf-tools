use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for player movement, each sent through the loop so it is recorded and replayed.
pub(crate) struct GameMovementCommands;

impl GameMovementCommands {
  /// Registers movement commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameNoclipCommand>());
  }
}
