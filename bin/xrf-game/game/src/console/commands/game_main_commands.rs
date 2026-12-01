use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// The console's commands for what the main thread's work costs, read from what play keeps of it on the main thread,
/// so they answer at once, while the level opens too.
pub(crate) struct GameMainCommands;

impl GameMainCommands {
  /// The main thread's times' command.
  pub(crate) const MAIN_TIMES: &'static str = "main_times";

  /// Puts the main thread's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::MAIN_TIMES,
      "",
      "what the main thread's work cost over the last second: each iteration with its wait for events left out and \
       its events, flow, console, layers' update and draw, then each build of the developer layer with its game side, \
       egui run and tessellation, each its latest, mean and worst milliseconds, and how many iterations and builds \
       came a second",
      |state: &mut GameConsoleState<'_>, _: Option<&str>| ConsoleAnswer::succeed(state.main_times.describe()),
    ));
  }
}
