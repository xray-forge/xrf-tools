use clap::ValueEnum;

use crate::input::game_window_input::GameWindowInput;

/// Whether window input plays from the start, as `--window-input` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameWindowInputArgument {
  /// Window input plays.
  #[default]
  On,
  /// Only control endpoint input plays, so an agent-driven run holds its pose; `window_input on` restores the window.
  Off,
}

impl From<GameWindowInputArgument> for GameWindowInput {
  /// Creates window input from `--window-input`, playing when it says on.
  fn from(argument: GameWindowInputArgument) -> Self {
    Self::of_playing(argument == GameWindowInputArgument::On)
  }
}
