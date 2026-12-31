use serde::{Deserialize, Serialize};

use crate::description::field::game_field_shape::GameFieldShape;

/// Field of a definition or of a part of one, or a parameter of a script function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFieldDescription {
  /// Name that a definition or a call writes (`rate`).
  pub name: String,
  /// Meaning of the field.
  pub about: String,
  /// Shape of the field's contents.
  #[serde(flatten)]
  pub shape: GameFieldShape,
  /// Value used when the field is left out, as a definition writes it; null when it has none.
  pub default: Option<String>,
  /// Whether it must be written, where the part it stands in is. A part must when one of its own fields must.
  #[serde(rename = "required")]
  pub is_required: bool,
}
