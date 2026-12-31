use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Equipment that each creature wears, as X-Ray's `HitOutfitEffect` reads its outfit and helmet. The crate that places
/// items implements it, so health depends on no inventory.
pub trait CreatureEquipment {
  /// Returns the items that `wearer` wears, in the order they weaken a hit. Those that are no armour change nothing.
  fn list_worn(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Vec<ObjectId>;
}
