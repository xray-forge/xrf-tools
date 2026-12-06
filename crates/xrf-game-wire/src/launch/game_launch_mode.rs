use serde::Deserialize;

/// Movement mode of a bridge-started game, as `game_start`'s `mode` and `--mode` name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLaunchMode {
  /// Free camera through everything.
  Fly,
  /// On foot on the level's collision, the game's default.
  Walk,
}

impl GameLaunchMode {
  /// Returns the command-line name.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Fly => "fly",
      Self::Walk => "walk",
    }
  }
}
