use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One read of the running game, which a `read` request asks for by its name with its arguments as values. Every run
/// answers it, paused or not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameReadDescription {
  /// Its name (`alife`).
  pub name: String,
  /// What it answers, with what its answer alone does not tell.
  pub about: String,
  /// Its arguments as JSON Schema: an object of them by name, the required ones listed, no other names taken. An
  /// argument several reads name alike is of one kind and bounds in all of them.
  pub input: Value,
}
