use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;
use xrf_game_contract::Difficulty;

/// Rules of a game, chosen at its start, changed in play by a world command and kept across levels.
///
/// They are saved, digested and named in a recording's header, so loads and replays follow the rules of the original
/// game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Archived)]
#[serde(deny_unknown_fields)]
pub struct GameRules {
  /// Difficulty, which sets the hit power of the player's shots and the size of a dead stalker's drops.
  pub difficulty: Difficulty,
}
