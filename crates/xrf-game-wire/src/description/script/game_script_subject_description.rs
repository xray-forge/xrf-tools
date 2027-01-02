use serde::{Deserialize, Serialize};

/// Object that a script function is called on, its first argument.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptSubjectDescription {
  /// Type of the object, one of the side's `object_types`.
  pub r#type: String,
  /// Whether a call may leave it out, and is then about the world.
  pub is_optional: bool,
}
