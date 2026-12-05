use xrf_game_objects::{ObjectId, ObjectRegistry};

/// What each creature wears for health to weigh its hits by, which whoever places items implements so health depends
/// on no inventory: the items in its outfit and helmet slots, as `HitOutfitEffect` reads them.
pub trait CreatureEquipment {
  /// Returns the item in `wearer`'s outfit slot; `None` for none.
  fn get_outfit(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId>;

  /// Returns the item in `wearer`'s helmet slot; `None` for none.
  fn get_helmet(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId>;
}
