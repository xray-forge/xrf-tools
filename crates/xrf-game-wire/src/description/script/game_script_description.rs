use serde::{Deserialize, Serialize};

use crate::description::script::game_script_side_description::GameScriptSideDescription;

/// Native API of the game's scripts, without anything a mod adds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptDescription {
  /// Version of the API, by semantic versioning (`0.1.0`).
  pub api_version: String,
  /// API of scripts that run in the tick, whose changes are saved and replayed.
  pub simulation: GameScriptSideDescription,
}
