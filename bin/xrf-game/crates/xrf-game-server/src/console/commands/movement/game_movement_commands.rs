use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the movement of the player. They go through the loop, so they are recorded and replayed.
pub(crate) struct GameMovementCommands;

impl GameMovementCommands {
  /// Registers movement commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameNoclipCommand>());
  }
}
