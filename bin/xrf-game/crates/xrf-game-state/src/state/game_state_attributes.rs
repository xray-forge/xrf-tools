use xrf_game_attributes::{AttributeBase, AttributeId, AttributeSource, AttributeSources, AttributeValues};
use xrf_game_inventory::Inventory;
use xrf_game_objects::ObjectId;

use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::state::game_state::GameState;

impl GameState {
  /// Returns what `read` makes of the current attribute values of `creature`, with what it wears and the effects on it.
  pub fn read_attributes<R>(&self, creature: ObjectId, read: impl FnOnce(AttributeValues<'_>) -> R) -> R {
    let inventory: Inventory<'_> = self.get_inventory();
    let worn: [&dyn AttributeSource; 1] = [&inventory];
    let sources: AttributeSources<'_> = AttributeSources::new(&self.static_data.attributes, &worn);

    read(sources.read(
      &self.world.objects,
      creature,
      self.world.stores.attributes.get(creature),
    ))
  }

  /// Returns the base of `attribute` of `creature`, from its row or from the system that reads the attribute.
  ///
  /// Returns `None` for a value that a system keeps itself, such as health, and for one that nothing reads of this
  /// creature.
  pub fn find_attribute_base(&self, creature: ObjectId, attribute: AttributeId) -> Option<f32> {
    match self.static_data.attributes.get(attribute)?.base {
      // What the creature wears changes no base, so it is not asked.
      AttributeBase::Stored { .. } => {
        AttributeValues::new(&self.static_data.attributes, self.world.stores.attributes.get(creature))
          .get_base(attribute)
      }
      AttributeBase::Owned => None,
      AttributeBase::Configured => match attribute {
        AttributeId::CARRY_WEIGHT => self
          .get_inventory()
          .find_inventory(&self.world.objects, creature)
          .map(|inventory| inventory.max_weight),
        AttributeId::POWER_RESTORE => self
          .world
          .stores
          .stamina
          .contains(creature)
          .then_some(self.static_data.stamina.satiety_restore),
        AttributeId::SATIETY_RESTORE => self.world.stores.stamina.contains(creature).then_some(0.0),
        _ => self.get_health().find_base(
          creature,
          attribute,
          &self.world.objects,
          &GameCreatureEquipment::new(&self.static_data, &self.world.stores.inventory),
        ),
      },
    }
  }
}
