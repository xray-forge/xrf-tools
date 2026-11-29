use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// The console's commands for the loop's pace: the developer's pause and steps under it. The loop's, not the state's:
/// neither is recorded, both work during a replay, and a command sent while paused waits for the tick that takes it.
pub(crate) struct GamePaceCommands;

impl GamePaceCommands {
  /// Puts the pace's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "pause",
      "[on|off]",
      "pauses the game's ticks, drawing on, or runs them again; switches with none, as Escape and Pause do",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| state.with_pace(|pace| pace.pause(argument)),
    ));
    registry.register(ConsoleCommand::new(
      "step",
      "[ticks]",
      "runs the game a number of ticks, one unless given, at its rate, then pauses it",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| state.with_pace(|pace| pace.step(argument)),
    ));
  }
}
