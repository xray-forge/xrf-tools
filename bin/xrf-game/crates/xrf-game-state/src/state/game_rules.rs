use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_game_serialization::StateSerialize;

use crate::difficulty::difficulty_choice::DifficultyChoice;

/// Rules of a game, chosen at its start, changed in play by a world command and kept across levels.
///
/// They are saved, digested and named in a recording's header, so loads and replays follow the rules of the original
/// game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, StateSerialize)]
#[serde(deny_unknown_fields)]
pub struct GameRules {
  /// Choice that the game plays of each difficulty of its definitions, by the difficulty's name.
  pub difficulties: BTreeMap<String, DifficultyChoice>,
}
