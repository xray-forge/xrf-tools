use serde::{Deserialize, Serialize};

use crate::description::field::game_field_description::GameFieldDescription;

/// Fields that one word picks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDefinitionVariantDescription {
  /// Word that picks them, described with the field that takes it.
  pub name: String,
  /// Fields, each a value or a list of values.
  pub fields: Vec<GameFieldDescription>,
}
