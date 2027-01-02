use serde::{Deserialize, Serialize};

/// Field of an event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptEventFieldDescription {
  /// Name by which a condition and a handler read it.
  pub name: String,
  /// Type as an event's definition writes it: `entity`, `number`, `text` or `boolean`.
  pub r#type: String,
  /// Type of the object that an `entity` is, one of the side's `object_types`; null for the other types.
  pub object_type: Option<String>,
  /// Whether it may hold nothing. An object it holds may be gone from the game, as an item that was used up.
  pub is_optional: bool,
}
