use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// The game's difficulty (`ESingleGameDifficulty`), a game-wide rule: it picks the hit power the player's shots carry
/// among a weapon's, everyone else's carrying the master's, and the counts a dead stalker's drops are drawn between.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Archived)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Difficulty {
  #[archived(tag = 0)]
  Novice,
  #[archived(tag = 1)]
  #[default]
  Stalker,
  #[archived(tag = 2)]
  Veteran,
  #[archived(tag = 3)]
  Master,
}

impl Difficulty {
  /// Returns its index from the novice's 0 to the master's 3, as `ESingleGameDifficulty` numbers it and
  /// `drop_manager.ltx` names its `item_count_<index>` sections.
  pub fn get_index(self) -> usize {
    match self {
      Self::Novice => 0,
      Self::Stalker => 1,
      Self::Veteran => 2,
      Self::Master => 3,
    }
  }
}
