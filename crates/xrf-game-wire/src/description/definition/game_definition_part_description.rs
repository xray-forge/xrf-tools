use serde::{Deserialize, Serialize};

use crate::description::definition::game_definition_variants_description::GameDefinitionVariantsDescription;
use crate::description::definition::game_part_container::GamePartContainer;
use crate::description::field::game_field_description::GameFieldDescription;

/// Fields of a definition, or of a part of one that a field holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDefinitionPartDescription {
  /// Path of each field that holds the part (`fire`), with 1 for the number of a record and `name` for the name of a
  /// part of a map. The first names the part. The definition itself has one empty path.
  pub paths: Vec<String>,
  /// Container in which the field of the first path holds it.
  pub container: GamePartContainer,
  /// Meaning of the definition or the part.
  pub about: String,
  /// Fields, in the order the game declares them.
  pub fields: Vec<GameFieldDescription>,
  /// Further fields that the word of one of them picks; null when none does.
  pub variants: Option<GameDefinitionVariantsDescription>,
}
