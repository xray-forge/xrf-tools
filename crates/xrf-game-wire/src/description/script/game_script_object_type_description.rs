use serde::{Deserialize, Serialize};

/// Type of the objects that scripts hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptObjectTypeDescription {
  /// Name of the type (`Creature`), unique in its side.
  pub name: String,
  pub about: String,
  /// Type that it is a kind of, and whose functions it takes too; null for that of every object.
  pub parent: Option<String>,
}
