use clap::ValueEnum;
use xrf_game_presentation::GameWindowInput;

/// Value of `--window-input`: whether window input plays from the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameWindowInputArgument {
  /// Window input controls the game.
  #[default]
  On,
  /// Only the control endpoint controls the game, until `window_input on`.
  Off,
}

impl From<GameWindowInputArgument> for GameWindowInput {
  /// Creates window input that plays when `argument` is `On`.
  fn from(argument: GameWindowInputArgument) -> Self {
    Self::of_playing(argument == GameWindowInputArgument::On)
  }
}
