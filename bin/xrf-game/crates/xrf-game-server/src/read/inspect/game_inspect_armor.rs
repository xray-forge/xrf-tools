use xrf_game_health::{ArmorDefinition, WornArmor};
use xrf_game_inventory::Inventory;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

/// Armour that an inspected creature wears.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectArmor {
  pub(crate) item: ObjectId,
  pub(crate) entity: EntityName,
  pub(crate) condition: f32,
  /// Name of the slot it is worn in.
  pub(crate) slot: String,
  pub(crate) definition: ArmorDefinition,
}

impl GameInspectArmor {
  /// Copies `armor`, with its entity from `objects` and its slot from `inventory`; `None` for an item without a record
  /// or a place.
  pub(crate) fn of(armor: &WornArmor<'_>, objects: &ObjectRegistry, inventory: Inventory<'_>) -> Option<Self> {
    Some(Self {
      item: armor.item,
      entity: objects.get_entity(armor.item)?.clone(),
      condition: armor.condition,
      slot: String::from(inventory.get_place_name(armor.item)?),
      definition: armor.definition.clone(),
    })
  }
}
