use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

/// Inventory access that firearms need: the item in a holder's hand, the items carried and new ammo boxes.
///
/// The crate that places items implements it, so the weapons depend on no inventory. The rounds in a box stay in the
/// registry, and the weapons change them there. X-Ray's `CWeapon` uses its owner's `CInventory` through `m_pInventory`.
pub trait HolderInventory {
  /// Returns the item in the hand of `holder` (`CInventory::ActiveItem`), or `None` for empty hands.
  fn get_active_item(&self, objects: &ObjectRegistry, holder: ObjectId) -> Option<ObjectId>;

  /// Returns every item `holder` carries, in the order its boxes are searched (`CInventory::GetAny`).
  fn list_items(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId>;

  /// Returns the rounds in a full box of ammo `entity` (`box_size`), or `None` for an entity without boxes.
  fn get_box_size(&self, entity: &EntityName) -> Option<u16>;

  /// Creates a full box of ammo `entity` in the hands of `holder`, as X-Ray's `CWeapon::SpawnAmmo`. The weapons then
  /// set its rounds. Returns `None` where no box can be made.
  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, entity: &EntityName) -> Option<ObjectId>;
}
