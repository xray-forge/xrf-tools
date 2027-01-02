use serde::{Deserialize, Serialize};

use crate::description::field::game_value_description::GameValueDescription;

/// Answer of a script function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptResultDescription {
  pub value: GameValueDescription,
  /// Whether an object of the subject's type may have no value while it is in the game. One that is gone never has one.
  pub is_optional: bool,
}
