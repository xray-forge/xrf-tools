use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
use crate::console::commands::alife::game_alife_events_command::GameAlifeEventsCommand;
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::commands::alife::game_find_command::GameFindCommand;
use crate::console::commands::alife::game_spawn_command::GameSpawnCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for A-Life: its state, its event history, the object search and the creature spawn.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// Name of the A-Life command group.
  pub(crate) const ALIFE: &'static str = "alife";

  /// Registers A-Life commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameAlifeCommand>());
    registry.register(ConsoleCommand::of::<GameAlifeStatusCommand>());
    registry.register(ConsoleCommand::of::<GameAlifeEventsCommand>());
    registry.register(ConsoleCommand::of::<GameFindCommand>());
    registry.register(ConsoleCommand::of::<GameSpawnCommand>());
  }
}
