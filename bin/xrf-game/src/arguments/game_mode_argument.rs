use clap::ValueEnum;

/// Movement mode, as `--mode` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameModeArgument {
  /// Free camera passing through everything.
  Fly,
  /// Walking actor on the level's physics collision.
  #[default]
  Walk,
}
