use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::description::field::game_word_description::GameWordDescription;

/// Value of a field, each value of its list, or the result of a script function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameValueDescription {
  /// JSON Schema of the value, with its bounds. A file writes an array, such as a position, as numbers split by commas.
  pub schema: Value,
  /// Unit of its numbers (`metres`); null when they have none.
  pub unit: Option<String>,
  /// Kind of definition whose name it is; null when it names none.
  pub reference: Option<String>,
  /// Words it takes, with their meanings; empty when it takes none.
  pub words: Vec<GameWordDescription>,
}
