use serde::{Deserialize, Serialize};
use xrf_game_contract::Difficulty;
use xrf_game_serialization::StateSerialize;

/// Rules of a game, chosen at its start, changed in play by a world command and kept across levels.
///
/// They are saved, digested and named in a recording's header, so loads and replays follow the rules of the original
/// game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, StateSerialize)]
#[serde(deny_unknown_fields)]
pub struct GameRules {
  /// Difficulty, which sets the hit power of the player's shots and the size of a dead stalker's drops.
  pub difficulty: Difficulty,
}
