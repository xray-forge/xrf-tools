use xrf_game_objects::ObjectId;

use crate::loot::loot_make::LootMake;
use crate::loot::loot_wear::LootWear;

/// What a death does to its body's inventory, decided before anything changes so a script may change it: the items
/// released, the weapons worn, and the items made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeathLootPlan {
  pub released: Vec<ObjectId>,
  pub worn: Vec<LootWear>,
  pub made: Vec<LootMake>,
}

impl DeathLootPlan {
  /// Whether the plan changes nothing.
  pub fn is_empty(&self) -> bool {
    self.released.is_empty() && self.worn.is_empty() && self.made.is_empty()
  }
}
