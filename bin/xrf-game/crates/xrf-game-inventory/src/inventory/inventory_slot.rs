/// One slot of the inventory, as `[inventory]` declares it (`slot_persistent_N`, `slot_active_N`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InventorySlot {
  /// Whether its item stays out of trade (`slot_persistent_N`), as the bolt's does.
  pub is_persistent: bool,
  /// Whether its item can be taken in hand (`slot_active_N`); an outfit's cannot.
  pub is_active: bool,
}
