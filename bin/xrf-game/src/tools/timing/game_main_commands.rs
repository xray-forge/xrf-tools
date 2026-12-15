use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::timing::game_main_times::GameMainTimes;

/// Console commands for main thread costs, answered at once from the record the game is assembled with
/// (`GameMainTimes`), also during loading.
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
       its events, flow, console, layers' update and draw, then each build of the overlay with its game side, \
       egui run and tessellation, each its latest, mean and worst milliseconds, and how many iterations and builds \
       came a second",
      |state: &mut GameConsoleState<'_>, _: Option<&str>| {
        state.with_extension(Self::MAIN_TIMES, |times: &mut GameMainTimes| {
          ConsoleAnswer::succeed(times.describe())
        })
      },
    ));
  }
}
