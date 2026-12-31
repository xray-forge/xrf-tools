use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::damage::game_damage_events_command::GameDamageEventsCommand;
use crate::console::commands::damage::game_damage_table_command::GameDamageTableCommand;
use crate::console::commands::damage::game_hit_command::GameHitCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the hits that creatures take. Those of the group only read the game, and `hit` goes through the
/// loop, so it is recorded and replayed.
pub(crate) struct GameDamageCommands;

impl GameDamageCommands {
  /// Name of the command group.
  pub(crate) const DAMAGE: &'static str = "damage";

  /// Registers damage commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameDamageEventsCommand>());
    registry.register(ConsoleCommand::of::<GameDamageTableCommand>());
    registry.register(ConsoleCommand::of::<GameHitCommand>());
  }
}
