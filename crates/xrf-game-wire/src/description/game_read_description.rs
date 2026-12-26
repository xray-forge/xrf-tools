use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Read of the running game, requested by a `read` request with its name and argument values. Every run answers it,
/// paused or not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameReadDescription {
  /// Name of the read (`alife`).
  pub name: String,
  /// Content of the answer, with the notes needed to understand it.
  pub about: String,
  /// JSON Schema of the arguments: an object of them by name that lists the required ones and allows no other names. An
  /// argument name shared by several reads has the same kind and bounds in all of them.
  pub input: Value,
}
