use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::input::game_window_input::GameWindowInput;

/// The console's commands for whether the window's own input plays: presentation's, not the loop's, so none is recorded
/// and each works whether a game runs or not, while it is paused and during a replay. The tools bar's General menu runs
/// them as lines, and the bridge reaches them through its console, so an agent that set a scene up hands the keyboard
/// and the mouse back without a restart; a person at the machine takes them back with the takeover chord, which runs
/// `window_input on` (`GameWindowTakeover`).
pub(crate) struct GameInputCommands;

impl GameInputCommands {
  /// The window input's command.
  pub(crate) const WINDOW_INPUT: &'static str = "window_input";

  /// The line that lets the window's input play, as the takeover chord runs it.
  pub(crate) const ON: &'static str = "window_input on";

  /// The line that leaves only the control endpoint's input playing.
  pub(crate) const OFF: &'static str = "window_input off";

  /// Puts the window input's commands into `registry`.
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

  /// Shows whether `window_input` plays where `line` says nothing, else lets it play or not as it says, answering
  /// what it is now; a word other than on or off changes nothing.
  pub(crate) fn run(window_input: &mut GameWindowInput, line: &str) -> ConsoleAnswer {
    let is_playing: bool = match GameConsoleSwitch::read(line) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => return ConsoleAnswer::succeed(Self::describe(window_input.is_playing())),
      Err(refusal) => return refusal,
    };
    let mut lines: Vec<String> = Self::describe(is_playing);

    if window_input.set_playing(is_playing) {
      log::info!(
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

  /// How the window's input is said: the line that sets it as it stands, then what that means.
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
