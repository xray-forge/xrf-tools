use serde::{Deserialize, Serialize};

use crate::description::definition::game_definition_part_description::GameDefinitionPartDescription;

/// Kind of definition, such as a weapon or an item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDefinitionKindDescription {
  /// Word that names the kind in headers (`weapon` in `[weapon.wpn_ak74]`).
  pub name: String,
  /// Definition itself, then each part of it once, before the parts that part holds.
  pub parts: Vec<GameDefinitionPartDescription>,
}
