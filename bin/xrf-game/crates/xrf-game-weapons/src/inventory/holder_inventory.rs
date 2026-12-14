use xrf_game_objects::{ObjectId, ObjectRegistry};

/// What firearms read and change of a holder's inventory, which whoever places items implements so the weapons depend
/// on no inventory: the item in its hand, what it carries, a box's size and a new box in its hands. A box's own rounds
/// stay the registry's, emptied and topped up by the weapons as `CWeaponAmmo::Get` does. It is to the weapons what
/// `CreatureEquipment` is to health, and stands where X-Ray's `CWeapon` reaches its owner's `CInventory` through
/// `m_pInventory`.
pub trait HolderInventory {
  /// Returns the item `holder` holds in hand (`CInventory::ActiveItem`); `None` with empty hands.
  fn get_active_item(&self, objects: &ObjectRegistry, holder: ObjectId) -> Option<ObjectId>;

  /// Returns every item `holder` carries, in the order its boxes are searched (`CInventory::GetAny`).
  fn list_items(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId>;

  /// Returns how many rounds a box of ammo `section` holds (`box_size`); `None` for a section boxing none.
  fn get_box_size(&self, section: &str) -> Option<u16>;

  /// Makes a new box of ammo `section` in `holder`'s hands, full as every new box is, and returns it: the box
  /// `CWeapon::SpawnAmmo` spawns, whose rounds the weapons then set. `None` where none can be made.
  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, section: &str) -> Option<ObjectId>;
}
