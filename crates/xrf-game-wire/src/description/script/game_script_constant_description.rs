use serde::{Deserialize, Serialize};

/// Object that scripts reach by a name of its own. It is always there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptConstantDescription {
  /// Name of the constant (`ACTOR`), unique in its side.
  pub name: String,
  pub about: String,
  /// Type of the object, one of the side's `object_types`.
  pub r#type: String,
}
