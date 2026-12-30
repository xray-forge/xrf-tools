use xrf_game_objects::ObjectId;

use crate::definition::armor_definition::ArmorDefinition;

/// Armour that a creature wears, such as an outfit or a helmet, with its current condition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornArmor<'a> {
  pub item: ObjectId,
  pub definition: &'a ArmorDefinition,
  /// Condition from 0 to 1, which scales the protection. It is 1 for an item without a row.
  pub condition: f32,
}
