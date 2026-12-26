use serde::Deserialize;

/// Movement mode of a game started by a bridge, the value of `game_start`'s `mode` and of `--mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLaunchMode {
  /// Free camera that passes through everything.
  Fly,
  /// Walking on the level's collision, the game's default.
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
