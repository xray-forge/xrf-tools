use xrf_game_objects::ObjectId;

use crate::definition::armor_definition::ArmorDefinition;

/// Outfit or helmet that a creature wears, with its armour and its current condition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornArmor<'a> {
  pub item: ObjectId,
  /// Whether the item is worn as the helmet.
  pub is_helmet: bool,
  pub definition: &'a ArmorDefinition,
  /// Condition from 0 to 1, which scales the protection. It is 1 for an item without a row.
  pub condition: f32,
}
