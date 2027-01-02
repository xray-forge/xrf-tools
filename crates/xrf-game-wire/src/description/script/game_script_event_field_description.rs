use serde::{Deserialize, Serialize};

/// Field of an event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptEventFieldDescription {
  /// Name by which a condition and a handler read it.
  pub name: String,
  /// Type as an event's definition writes it: `entity`, `number`, `text` or `boolean`.
  pub r#type: String,
  /// Whether it may hold nothing.
  pub is_optional: bool,
}
