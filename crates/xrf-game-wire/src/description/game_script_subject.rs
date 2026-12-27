use serde::{Deserialize, Serialize};

/// What a script function is asked of. It is written by its lowercase name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameScriptSubject {
  /// Object of the game, by its id.
  Entity,
}
