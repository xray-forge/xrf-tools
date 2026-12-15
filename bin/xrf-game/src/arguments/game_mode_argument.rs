use clap::ValueEnum;
use xrf_game_movement::MovementMode;

/// Movement mode, as `--mode` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameModeArgument {
  /// Free camera passing through everything.
  Fly,
  /// Walking actor on the level's physics collision.
  #[default]
  Walk,
}

impl From<GameModeArgument> for MovementMode {
  fn from(argument: GameModeArgument) -> Self {
    match argument {
      GameModeArgument::Fly => Self::Fly,
      GameModeArgument::Walk => Self::Walk,
    }
  }
}
