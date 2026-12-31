use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::patrol::game_patrol_list_command::GamePatrolListCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the patrols of the level. They only read the game.
pub(crate) struct GamePatrolCommands;

impl GamePatrolCommands {
  /// Name of the patrol command group.
  pub(crate) const PATROL: &'static str = "patrol";

  /// Registers patrol commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GamePatrolListCommand>());
  }
}
