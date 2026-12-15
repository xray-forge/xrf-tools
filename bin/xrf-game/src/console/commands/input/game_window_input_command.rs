use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::GameLaunch;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::input::game_window_input::GameWindowInput;

/// What `window_input` takes: whether the window's keyboard and mouse play, shown with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameWindowInputArguments {
  /// The window's keyboard and mouse play on, or only an agent's input off; shown with none
  pub(crate) switch: Option<bool>,
}

/// `window_input [on|off]`: shows whether the window's keyboard and mouse play, or sets it. The General menu and the
/// bridge run it as lines, and the takeover chord runs it on (`GameWindowTakeover`). Every run holds it, so the person
/// at the machine can always take the keyboard and mouse back.
pub(crate) struct GameWindowInputCommand;

impl GameWindowInputCommand {
  /// Sets `window_input` to `switch`, answering the state it stands at; with none, shows it.
  pub(crate) fn switch(window_input: &mut GameWindowInput, switch: Option<bool>) -> ConsoleAnswer {
    let Some(is_playing) = switch else {
      return ConsoleAnswer::succeed(Self::describe(window_input.is_playing()));
    };
    let mut lines: Vec<String> = Self::describe(is_playing);

    if window_input.set_playing(is_playing) {
      log::info!(
        target: GameLaunch::LOG_TARGET,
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
    let line: String = Self::create_line(&GameWindowInputArguments {
      switch: Some(is_playing),
    })
    .unwrap_or_else(|refusal| refusal.to_string());

    vec![
      line,
      String::from(if is_playing {
        "The window's keyboard and mouse play"
      } else {
        "The window's keyboard and mouse play nothing: only the control endpoint's input does"
      }),
    ]
  }
}

impl CommandDeclaration for GameWindowInputCommand {
  const NAME: &'static str = "window_input";
  const ABOUT: &'static str =
    "shows whether the window's keyboard and mouse play; off leaves only an agent's input, on gives them back";

  type Availability = Release;
  type Arguments = GameWindowInputArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWindowInputCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameWindowInputArguments) -> ConsoleReply {
    ConsoleReply::Now(Self::switch(state.window_input, arguments.switch))
  }
}
