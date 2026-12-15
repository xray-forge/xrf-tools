use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;
use xrf_game_contract::Difficulty;

/// The rules a game is played by, chosen as a new game starts, changed in play by a world command and kept across
/// levels: saved and digested beside its progress, and named by a recording's header, so a load and a replay play by
/// the rules the game was played by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Archived)]
#[serde(deny_unknown_fields)]
pub struct GameRules {
  /// The hit power of the player's shots and the counts of a dead stalker's drops.
  pub difficulty: Difficulty,
}
