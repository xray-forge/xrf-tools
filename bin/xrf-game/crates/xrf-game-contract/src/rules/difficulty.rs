use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// Difficulty of the game (`ESingleGameDifficulty`), kept in saves and changeable during play.
///
/// It selects the hit power of the player's shots, while everyone else's use the master's. It also selects the range
/// that the counts of a dead stalker's drops are drawn from.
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
  /// Every difficulty, in the order of its index.
  pub const ALL: [Self; 4] = [Self::Novice, Self::Stalker, Self::Veteran, Self::Master];

  /// Returns the next difficulty, with novice after master, for a menu that cycles through them.
  pub fn get_next(self) -> Self {
    Self::ALL[(self.get_index() + 1) % Self::ALL.len()]
  }

  /// Returns the index, from 0 for novice to 3 for master, as in `ESingleGameDifficulty` and in the
  /// `item_count_<index>` sections of `drop_manager.ltx`.
  pub fn get_index(self) -> usize {
    match self {
      Self::Novice => 0,
      Self::Stalker => 1,
      Self::Veteran => 2,
      Self::Master => 3,
    }
  }
}
