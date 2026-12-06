use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Console commands for main thread costs, answered at once from play's own record, also during loading.
pub(crate) struct GameMainCommands;

impl GameMainCommands {
  /// Main thread times command.
  pub(crate) const MAIN_TIMES: &'static str = "main_times";

  /// Registers main thread commands.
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
