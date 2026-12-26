use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_tools_family::GameToolsFamily;
use crate::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;
use crate::timing::commands::game_timings_main_command::GameTimingsMainCommand;
use crate::timing::commands::game_timings_tick_command::GameTimingsTickCommand;

/// Console commands for the cost of the loop's ticks, the main thread's iterations and the drawn frames.
///
/// Each reads what its thread publishes, without waiting for the thread.
pub(crate) struct GameTimingsCommands;

impl GameTimingsCommands {
  /// Name of the timings group.
  pub(crate) const TIMINGS: &'static str = "timings";

  /// Registers the timings commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameToolsFamily>) {
    registry.register(ConsoleCommand::of::<GameTimingsTickCommand>());
    registry.register(ConsoleCommand::of::<GameTimingsMainCommand>());
    registry.register(ConsoleCommand::of::<GameTimingsFrameCommand>());
  }
}
