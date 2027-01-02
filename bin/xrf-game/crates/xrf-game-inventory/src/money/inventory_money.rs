use xrf_game_objects::ObjectId;

use crate::inventory::inventory::Inventory;

impl Inventory<'_> {
  /// Returns the money of `owner`, 0 for one that keeps none.
  pub fn get_money(self, owner: ObjectId) -> u32 {
    self.stores.money.get(owner)
  }
}
