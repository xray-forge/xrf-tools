use serde::{Deserialize, Serialize};

/// Subject that a script function is asked of. It is written by its snake case name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameScriptSubject {
  /// Nothing: the function is about the world, and its parameters are all its arguments.
  None,
  /// Object of the game, by its id.
  Entity,
  /// Object of the game where a call names one, else nothing.
  OptionalEntity,
}
