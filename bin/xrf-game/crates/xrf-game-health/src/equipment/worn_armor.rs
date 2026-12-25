use xrf_game_objects::ObjectId;

use crate::definition::armor_definition::ArmorDefinition;

/// An outfit or helmet a creature wears, as its hits meet it: the item, what it gives them and its
/// condition now, which weighs its protection and armour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornArmor<'a> {
  pub item: ObjectId,
  /// Whether it is worn on the head, over an outfit or none.
  pub is_helmet: bool,
  pub definition: &'a ArmorDefinition,
  /// Between 0 and 1; 1 for an item with no row.
  pub condition: f32,
}
