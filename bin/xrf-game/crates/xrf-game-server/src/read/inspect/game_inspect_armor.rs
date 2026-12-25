use xrf_game_health::{ArmorDefinition, WornArmor};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// An outfit or helmet an inspected creature wears, copied from health by the inspect read: the item, its section, its
/// condition and what it gives the hits on its wearer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectArmor {
  pub(crate) item: ObjectId,
  pub(crate) section: String,
  pub(crate) condition: f32,
  pub(crate) is_helmet: bool,
  pub(crate) definition: ArmorDefinition,
}

impl GameInspectArmor {
  /// Copies `armor`, its section read from `objects`.
  pub(crate) fn of(armor: &WornArmor<'_>, objects: &ObjectRegistry) -> Self {
    Self {
      item: armor.item,
      section: objects
        .get_records()
        .get(armor.item)
        .map_or_else(String::new, |record| record.section.clone()),
      condition: armor.condition,
      is_helmet: armor.is_helmet,
      definition: armor.definition.clone(),
    }
  }

  /// Returns what it is: `helmet` or `outfit`.
  pub(crate) fn get_kind(&self) -> &'static str {
    if self.is_helmet { "helmet" } else { "outfit" }
  }
}
