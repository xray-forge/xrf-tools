use clap::ValueEnum;
use xrf_game_presentation::GameWindowInput;

/// Value of `--window-input`: whether window input plays from the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameWindowInputArgument {
  /// Window input plays.
  #[default]
  On,
  /// Only control endpoint input plays, so an agent-driven run holds its pose; `window_input on` restores the window.
  Off,
}

impl From<GameWindowInputArgument> for GameWindowInput {
  /// Creates window input that plays when `argument` is `On`.
  fn from(argument: GameWindowInputArgument) -> Self {
    Self::of_playing(argument == GameWindowInputArgument::On)
  }
}
