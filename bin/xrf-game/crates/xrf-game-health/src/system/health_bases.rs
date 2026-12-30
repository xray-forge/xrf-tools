use xrf_game_attributes::AttributeId;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::definition::creature_condition::CreatureCondition;
use crate::equipment::creature_equipment::CreatureEquipment;
use crate::system::health::Health;

impl Health<'_> {
  /// Returns the base over which health reads `attribute` of creature `id`: a rate of its condition, its immunity, or 0
  /// for a protection and a gain of radiation, which nobody has of itself. Returns `None` for an attribute health does
  /// not read, and for an object whose hits are dropped.
  pub fn find_base(
    &self,
    id: ObjectId,
    attribute: AttributeId,
    objects: &ObjectRegistry,
    equipment: &dyn CreatureEquipment,
  ) -> Option<f32> {
    let condition: &CreatureCondition = Self::find_condition(self.get_configs(), id, objects)?;

    match attribute {
      AttributeId::HEALTH_RESTORE => return Some(condition.health_restore_rate),
      AttributeId::WOUNDS_HEALING => return Some(condition.wound_healing_rate),
      AttributeId::RADIATION_DECAY => return Some(condition.radiation_rate),
      AttributeId::RADIATION_GAIN => return Some(0.0),
      _ => {}
    }

    for rule in self.get_configs().get_rules().iter() {
      if rule.protection == Some(attribute) {
        return Some(0.0);
      }

      if rule.immunity == Some(attribute) {
        return Some(
          self
            .get_damage_model(id, objects, equipment)?
            .immunities
            .get(&rule.name),
        );
      }
    }

    None
  }
}
