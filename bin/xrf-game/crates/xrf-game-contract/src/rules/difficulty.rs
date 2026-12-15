use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// The game's difficulty (`ESingleGameDifficulty`), a rule of the game played, chosen as it starts, changed while it
/// plays and kept by its saves: it picks the hit power the player's shots carry among a weapon's, everyone else's
/// carrying the master's, and the counts a dead stalker's drops are drawn between.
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
  /// Every difficulty, from the novice's to the master's, in the order their indices number them.
  pub const ALL: [Self; 4] = [Self::Novice, Self::Stalker, Self::Veteran, Self::Master];

  /// Returns the next difficulty after this one, the novice's after the master's, as a menu steps through them.
  pub fn get_next(self) -> Self {
    Self::ALL[(self.get_index() + 1) % Self::ALL.len()]
  }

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
