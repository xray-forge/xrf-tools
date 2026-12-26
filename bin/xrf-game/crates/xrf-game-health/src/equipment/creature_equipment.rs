use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Outfit and helmet of each creature, as X-Ray's `HitOutfitEffect` reads them. The crate that places items implements
/// it, so health depends on no inventory.
pub trait CreatureEquipment {
  /// Returns the item in the outfit slot of `wearer`, or `None` for an empty slot.
  fn get_outfit(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId>;

  /// Returns the item in the helmet slot of `wearer`, or `None` for an empty slot.
  fn get_helmet(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId>;
}
