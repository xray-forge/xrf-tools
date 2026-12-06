use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;

/// Console commands for the loop's pause and steps. They are loop commands, not state: never recorded, usable during
/// replays, and taken at the next tick while paused.
pub(crate) struct GamePaceCommands;

impl GamePaceCommands {
  /// Pause command.
  pub(crate) const PAUSE: &'static str = "pause";

  /// Step command.
  pub(crate) const STEP: &'static str = "step";

  /// Creates the line that pauses (`On`), resumes (`Off`) or switches (`None`), as Escape and Pause do.
  pub(crate) fn create_pause_line(switch: Option<GameConsoleSwitch>) -> String {
    match switch {
      Some(switch) => format!("{} {}", Self::PAUSE, switch.get_word()),
      None => String::from(Self::PAUSE),
    }
  }

  /// Creates the line that steps `ticks` ticks.
  pub(crate) fn create_step_line(ticks: u64) -> String {
    format!("{} {ticks}", Self::STEP)
  }

  /// Registers pace commands.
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
