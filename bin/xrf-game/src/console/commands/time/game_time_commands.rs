use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::time::game_time_factor_command::GameTimeFactorCommand;
use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for game time. Changes go through the loop, so they are recorded, replayed and refused during
/// replays; reads happen between ticks.
pub(crate) struct GameTimeCommands;

impl GameTimeCommands {
  /// Registers time commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameTimeFactorCommand>());
    registry.register(ConsoleCommand::of::<GameTimeOfDayCommand>());
  }
}
