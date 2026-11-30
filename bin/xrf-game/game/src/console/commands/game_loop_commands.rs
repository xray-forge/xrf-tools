use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::timing::game_tick_times::GameTickTimes;

/// The console's commands for what the game loop's ticks cost, read from what the loop publishes beside its pace
/// without waiting on its thread.
pub(crate) struct GameLoopCommands;

impl GameLoopCommands {
  /// The tick times' command.
  pub(crate) const TICK_TIMES: &'static str = "tick_times";

  /// Puts the loop's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::TICK_TIMES,
      "",
      "what the game loop's ticks cost over the last second: the whole tick, the step, each system in it and the \
       frame's assembly, each its latest, mean and worst milliseconds, then how late ticks began and how many began \
       more than a tick late",
      |state: &mut GameConsoleState<'_>, _: Option<&str>| {
        state.with_tick_times(|times| ConsoleAnswer::succeed(GameTickTimes::describe(times)))
      },
    ));
  }
}
