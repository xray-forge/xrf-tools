use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::patrol::game_patrol_list_command::GamePatrolListCommand;
use crate::console::commands::patrol::game_patrol_walk_command::GamePatrolWalkCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for creatures' patrol walks. Changes go through the loop, so they are recorded, replayed and
/// refused during replays; the listing reads between ticks.
pub(crate) struct GamePatrolCommands;

impl GamePatrolCommands {
  /// The patrol group's name: its verbs list the patrols and walk one.
  pub(crate) const PATROL: &'static str = "patrol";

  /// Registers patrol commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GamePatrolListCommand>());
    registry.register(ConsoleCommand::of::<GamePatrolWalkCommand>());
  }
}
