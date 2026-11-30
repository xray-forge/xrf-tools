use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;

/// The console's commands for the loop's pace: the developer's pause and steps under it. The loop's, not the state's:
/// neither is recorded, both work during a replay, and a command sent while paused waits for the tick that takes it.
pub(crate) struct GamePaceCommands;

impl GamePaceCommands {
  /// The pause's command.
  pub(crate) const PAUSE: &'static str = "pause";

  /// The step's command.
  pub(crate) const STEP: &'static str = "step";

  /// The line that holds the game (`On`), lets it run (`Off`), or switches the pause (none), as Escape and the Pause
  /// key do.
  pub(crate) fn create_pause_line(switch: Option<GameConsoleSwitch>) -> String {
    match switch {
      Some(switch) => format!("{} {}", Self::PAUSE, switch.get_word()),
      None => String::from(Self::PAUSE),
    }
  }

  /// The line that steps the game `ticks` ticks.
  pub(crate) fn create_step_line(ticks: u64) -> String {
    format!("{} {ticks}", Self::STEP)
  }

  /// Puts the pace's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::PAUSE,
        "[on|off]",
        "pauses the game's ticks, drawing on, or runs them again; switches with none, as Escape and Pause do, a step \
         running stopped where it stands",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| state.with_pace(|pace| pace.pause(argument)),
      )
      .with_argument(GameConsoleSwitch::create_argument()),
    );
    registry.register(ConsoleCommand::new(
      Self::STEP,
      "[ticks]",
      "runs the game a number of ticks, one unless given, at its rate, then pauses it",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| state.with_pace(|pace| pace.step(argument)),
    ));
  }
}
