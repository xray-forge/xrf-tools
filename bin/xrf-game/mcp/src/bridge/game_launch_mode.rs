use serde::Deserialize;

/// How the player moves in a game the bridge starts, as `game_start`'s `mode` and the game's `--mode` name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLaunchMode {
  /// A free camera through everything: the game's default.
  Fly,
  /// On foot, the actor walking the level's collision.
  Walk,
}

impl GameLaunchMode {
  /// The mode as the game's command line names it.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Fly => "fly",
      Self::Walk => "walk",
    }
  }
}
