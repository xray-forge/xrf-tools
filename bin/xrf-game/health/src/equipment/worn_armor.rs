use xrf_game_objects::ObjectId;

use crate::config::armor_config::ArmorConfig;

/// An outfit or helmet a creature wears, as its hits meet it: the item, its section's config and its condition now,
/// which weighs its protection and armour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornArmor<'a> {
  pub item: ObjectId,
  pub config: &'a ArmorConfig,
  /// Between 0 and 1; 1 for an item with no row.
  pub condition: f32,
}
