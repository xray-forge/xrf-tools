use serde::{Deserialize, Serialize};

use crate::description::field::game_field_description::GameFieldDescription;

/// Fields that one word picks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDefinitionVariantDescription {
  /// Word that picks them, described with the field that takes it.
  pub name: String,
  /// Call that the word is written as, with the names of its parameters: `give_item(entity, item)`. `None` when
  /// the part is written as a record alone.
  pub call: Option<String>,
  /// Fields, each a value or a list of values.
  pub fields: Vec<GameFieldDescription>,
}
