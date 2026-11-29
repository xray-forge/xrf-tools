use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::alife::game_alife_read::GameAlifeRead;

/// The console's commands for A-Life, each a read of its state between two of the loop's ticks.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// Puts A-Life's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "alife_status",
      "",
      "where A-Life stands: its objects online and in squads, its distances, its last update",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameAlifeRead::STATUS),
    ));
  }
}
