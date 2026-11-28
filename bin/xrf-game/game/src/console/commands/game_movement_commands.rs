use xrf_game_console::{ConsoleCommand, ConsoleRegistry};
use xrf_game_movement::MovementCommand;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::state::game_command::GameCommand;

/// The console's commands for the player's movement, each a movement command sent through the loop, so it is recorded
/// and replayed.
pub(crate) struct GameMovementCommands;

impl GameMovementCommands {
  /// Puts movement's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "noclip",
      "",
      "switches between walking and flying through everything",
      |state: &mut GameConsoleState<'_>, _| {
        state.send(GameCommand::Movement(MovementCommand::ToggleMode), "Movement switched")
      },
    ));
  }
}
