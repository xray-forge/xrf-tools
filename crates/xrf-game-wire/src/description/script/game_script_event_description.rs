use serde::{Deserialize, Serialize};

/// Event of the game's own that rules, state machines and script callbacks hear.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptEventDescription {
  /// Name as `when.event` writes it (`death`), unique in its side.
  pub name: String,
  /// When it happens.
  pub about: String,
  /// Names of the parts that entities play in it.
  pub roles: Vec<String>,
}
