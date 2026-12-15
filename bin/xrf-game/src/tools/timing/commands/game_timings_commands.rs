use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::tools::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;
use crate::tools::timing::commands::game_timings_main_command::GameTimingsMainCommand;
use crate::tools::timing::commands::game_timings_tick_command::GameTimingsTickCommand;

/// Console commands for what the game's work costs: the loop's ticks, the main thread's iterations and the frames
/// drawn, each read from what its side publishes without waiting on it.
pub(crate) struct GameTimingsCommands;

impl GameTimingsCommands {
  /// The timings group's name: its verbs show one side's costs; its name alone lists them.
  pub(crate) const TIMINGS: &'static str = "timings";

  /// Registers the timings commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameTimingsTickCommand>());
    registry.register(ConsoleCommand::of::<GameTimingsMainCommand>());
    registry.register(ConsoleCommand::of::<GameTimingsFrameCommand>());
  }
}
