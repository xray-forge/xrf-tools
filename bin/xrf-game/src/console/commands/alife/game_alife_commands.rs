use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
use crate::console::commands::alife::game_alife_events_command::GameAlifeEventsCommand;
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::commands::alife::game_find_command::GameFindCommand;
use crate::console::commands::alife::game_spawn_command::GameSpawnCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for A-Life: state reads between loop ticks, the event history presentation keeps, the search of
/// its objects, and the spawn of a creature through the loop.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// The A-Life group's name: `alife` shows where it stands, its verbs its status and its events.
  pub(crate) const ALIFE: &'static str = "alife";

  /// Registers A-Life commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameAlifeCommand>());
    registry.register(ConsoleCommand::of::<GameAlifeStatusCommand>());
    registry.register(ConsoleCommand::of::<GameAlifeEventsCommand>());
    registry.register(ConsoleCommand::of::<GameFindCommand>());
    registry.register(ConsoleCommand::of::<GameSpawnCommand>());
  }
}
