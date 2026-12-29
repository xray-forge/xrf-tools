use xrf_game_health::{ArmorDefinition, WornArmor};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

/// Outfit or helmet an inspected creature wears.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectArmor {
  pub(crate) item: ObjectId,
  pub(crate) entity: EntityName,
  pub(crate) condition: f32,
  pub(crate) is_helmet: bool,
  pub(crate) definition: ArmorDefinition,
}

impl GameInspectArmor {
  /// Copies `armor`, with its entity from `objects`; `None` for an item without a record.
  pub(crate) fn of(armor: &WornArmor<'_>, objects: &ObjectRegistry) -> Option<Self> {
    Some(Self {
      item: armor.item,
      entity: objects.get_entity(armor.item)?.clone(),
      condition: armor.condition,
      is_helmet: armor.is_helmet,
      definition: armor.definition.clone(),
    })
  }

  /// Returns the kind of the item: `helmet` or `outfit`.
  pub(crate) fn get_kind(&self) -> &'static str {
    if self.is_helmet { "helmet" } else { "outfit" }
  }
}
