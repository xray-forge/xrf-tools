use serde::{Deserialize, Serialize};

/// Kind of a script function, which decides what it may do. It is written by its lowercase name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameScriptFunctionKind {
  /// Answers yes or no and changes nothing.
  Condition,
  /// Answers a value and changes nothing.
  Value,
  /// Changes the game, and answers whether its subject could take the change.
  Action,
}
