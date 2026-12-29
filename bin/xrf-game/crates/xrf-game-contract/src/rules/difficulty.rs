use serde::{Deserialize, Serialize};
use xrf_game_definition::DefinitionChoice;
use xrf_game_serialization::StateSerialize;

/// Difficulty of the game (`ESingleGameDifficulty`), kept in saves and changeable during play.
///
/// It selects the hit power of the player's shots, while everyone else's use the master's. It also selects the range
/// that the counts of a dead stalker's drops are drawn from.
#[derive(
  Clone, Copy, Debug, Default, DefinitionChoice, PartialEq, Eq, Hash, Serialize, Deserialize, StateSerialize,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Difficulty {
  /// The easiest.
  #[state(tag = 0)]
  Novice,
  /// The usual one.
  #[state(tag = 1)]
  #[default]
  Stalker,
  /// Harder than usual.
  #[state(tag = 2)]
  Veteran,
  /// The hardest.
  #[state(tag = 3)]
  Master,
}

impl Difficulty {
  /// Every difficulty, in the order of its index.
  pub const ALL: [Self; 4] = [Self::Novice, Self::Stalker, Self::Veteran, Self::Master];

  /// Returns the next harder difficulty; `None` for the hardest.
  pub fn get_harder(self) -> Option<Self> {
    Self::ALL.get(self.get_index() + 1).copied()
  }

  /// Returns the name that lines, definitions and recordings give it.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Novice => "novice",
      Self::Stalker => "stalker",
      Self::Veteran => "veteran",
      Self::Master => "master",
    }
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
