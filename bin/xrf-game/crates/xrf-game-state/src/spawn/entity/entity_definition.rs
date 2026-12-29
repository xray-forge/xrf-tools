use serde::Serialize;
use xrf_game_alife::AlifePart;
use xrf_game_definition::Definition;

use crate::spawn::entity::entity_kind::EntityKind;

/// Entity definition: the parts of an object that the world places or play makes. An item or a creature needs one only
/// for what its own definition does not say.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = EntityKind)]
pub struct EntityDefinition {
  /// Whether the shell of its model stands in the way of others, as an item's always does.
  #[field(default = false)]
  pub is_solid: bool,
  /// Whether it is a smart terrain, which the custom data of its placement configures.
  #[field(default = false)]
  pub is_smart_terrain: bool,
  /// When A-Life has it online, and what updates it offline.
  pub alife: AlifePart,
  /// Config file of its custom data, under `configs`. A placement with a text of its own uses that instead.
  pub custom_data: Option<String>,
  /// Name that scripts know its object by, unless its custom data gives one. Only one object has it at a time.
  pub story_id: Option<String>,
}
