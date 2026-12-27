use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::facts::game_fact_list_command::GameFactListCommand;
use crate::console::commands::facts::game_fact_set_command::GameFactSetCommand;
use crate::console::commands::facts::game_fact_test_command::GameFactTestCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the facts of the world. Changes go through the loop, so they are recorded, and refused during
/// replays.
pub(crate) struct GameFactCommands;

impl GameFactCommands {
  /// Name of the facts command group.
  pub(crate) const FACTS: &'static str = "facts";

  /// Registers facts commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameFactListCommand>());
    registry.register(ConsoleCommand::of::<GameFactSetCommand>());
    registry.register(ConsoleCommand::of::<GameFactTestCommand>());
  }
}
