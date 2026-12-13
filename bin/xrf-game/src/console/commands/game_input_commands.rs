use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};
use xrf_game_endpoint::GameEndpoint;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::input::game_window_input::GameWindowInput;

/// Console commands for whether window input plays. They belong to presentation, so they are not recorded and work
/// without a game, while paused and during replays. The General menu and the bridge run them as lines, and the takeover
/// chord runs `window_input on` (`GameWindowTakeover`).
pub(crate) struct GameInputCommands;

impl GameInputCommands {
  /// Window input command.
  pub(crate) const WINDOW_INPUT: &'static str = "window_input";

  /// Line enabling window input, as the takeover chord runs it.
  pub(crate) const ON: &'static str = "window_input on";

  /// Line leaving only control endpoint input.
  pub(crate) const OFF: &'static str = "window_input off";

  /// Registers window input commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::WINDOW_INPUT,
        "[on|off]",
        "shows whether the window's keyboard and mouse play; off leaves only an agent's input, on gives them back",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          Self::run(state.window_input, argument.unwrap_or_default())
        },
      )
      .with_argument(GameConsoleSwitch::create_argument()),
    );
  }

  /// Shows or sets `window_input` as `line` says, answering the current state; words other than on or off change
  /// nothing.
  pub(crate) fn run(window_input: &mut GameWindowInput, line: &str) -> ConsoleAnswer {
    let is_playing: bool = match GameConsoleSwitch::read(line) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => return ConsoleAnswer::succeed(Self::describe(window_input.is_playing())),
      Err(refusal) => return refusal,
    };
    let mut lines: Vec<String> = Self::describe(is_playing);

    if window_input.set_playing(is_playing) {
      log::info!(
        target: GameEndpoint::LOG_TARGET,
        "The window's keyboard, mouse and gamepads {}",
        if is_playing {
          "play again"
        } else {
          "are ignored: only the control endpoint's input plays"
        }
      );
    } else {
      lines.push(String::from("It stood so already"));
    }

    ConsoleAnswer::succeed(lines)
  }

  /// Describes the state: the line that sets it, then its meaning.
  fn describe(is_playing: bool) -> Vec<String> {
    vec![
      String::from(if is_playing { Self::ON } else { Self::OFF }),
      String::from(if is_playing {
        "The window's keyboard and mouse play"
      } else {
        "The window's keyboard and mouse play nothing: only the control endpoint's input does"
      }),
    ]
  }
}
