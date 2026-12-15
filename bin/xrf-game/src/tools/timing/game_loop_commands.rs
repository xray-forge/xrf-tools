use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::timing::game_tick_times::GameTickTimes;

/// Console commands for loop tick costs, read from what the loop publishes without waiting on its thread.
pub(crate) struct GameLoopCommands;

impl GameLoopCommands {
  /// Tick times command.
  pub(crate) const TICK_TIMES: &'static str = "tick_times";

  /// Registers loop commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::TICK_TIMES,
      "",
      "what the game loop's ticks cost over the last second: the whole tick, the step, each system in it and the \
       frame's assembly, each its latest, mean and worst milliseconds, then how late ticks began and how many began \
       more than a tick late",
      |state: &mut GameConsoleState<'_>, _: Option<&str>| match state.get_loop() {
        Some(game_loop) => ConsoleAnswer::succeed(GameTickTimes::read(game_loop).describe()),
        None => ConsoleAnswer::fail(GameConsoleState::NO_GAME),
      },
    ));
  }
}
