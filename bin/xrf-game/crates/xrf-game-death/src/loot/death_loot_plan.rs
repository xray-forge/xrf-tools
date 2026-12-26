use xrf_game_objects::ObjectId;

use crate::loot::loot_make::LootMake;
use crate::loot::loot_wear::LootWear;

/// Planned effect of a death on the body's inventory: items to release, weapons to wear and items to make. Nothing has
/// changed yet, so a script may change the plan.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeathLootPlan {
  pub released: Vec<ObjectId>,
  pub worn: Vec<LootWear>,
  pub made: Vec<LootMake>,
}

impl DeathLootPlan {
  /// Returns whether the plan changes nothing.
  pub fn is_empty(&self) -> bool {
    self.released.is_empty() && self.worn.is_empty() && self.made.is_empty()
  }
}
