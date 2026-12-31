use xrf_game_attributes::AttributeSource;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

/// Inventory access that weapons need: the item in a holder's hand, the items it has ready, new ammo boxes, what is
/// used up, what is fitted in a weapon, and as an [`AttributeSource`] the modifiers of what a weapon or its holder
/// wears.
///
/// The crate that places items implements it, so the weapons depend on no inventory. The rounds in a box stay in the
/// registry, and the weapons change them there. X-Ray's `CWeapon` uses its owner's `CInventory` through `m_pInventory`.
pub trait HolderInventory: AttributeSource {
  /// Returns the item in the hand of `holder` (`CInventory::ActiveItem`), or `None` for empty hands.
  fn get_active_item(&self, objects: &ObjectRegistry, holder: ObjectId) -> Option<ObjectId>;

  /// Returns the items `holder` has ready, in the order its boxes are searched (`CInventory::GetAny`). Rounds in a bag
  /// that must be opened first do not feed a weapon.
  fn list_ready(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId>;

  /// Returns the items fitted in `weapon`: those in its slots, and in theirs.
  fn list_fitted(&self, objects: &ObjectRegistry, weapon: ObjectId) -> Vec<ObjectId>;

  /// Returns the rounds in a full box of ammo `entity` (`box_size`), or `None` for an entity without boxes.
  fn get_box_size(&self, entity: &EntityName) -> Option<u16>;

  /// Creates a full box of ammo `entity` in the hands of `holder`, as X-Ray's `CWeapon::SpawnAmmo`. The weapons then
  /// set its rounds. Returns `None` where no box can be made.
  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, entity: &EntityName) -> Option<ObjectId>;

  /// Releases `item`, which its holder has used up in its hand, as by throwing it. What the hand holds next is the
  /// inventory's to choose.
  fn use_up(&mut self, objects: &mut ObjectRegistry, item: ObjectId);
}
