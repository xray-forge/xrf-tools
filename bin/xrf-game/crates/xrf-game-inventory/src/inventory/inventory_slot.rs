use serde::Serialize;

/// One slot of the inventory, as `[inventory]` declares it (`slot_persistent_N`, `slot_active_N`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct InventorySlot {
  /// Whether its item stays with its owner (`slot_persistent_N`), as the bolt's does: a drop of what is in hand
  /// refuses it (`CActor::g_PerformDrop`), and X-Ray keeps it out of trade. A drop naming the item still takes it.
  pub is_persistent: bool,
  /// Whether its item can be taken in hand (`slot_active_N`); an outfit's cannot.
  pub is_active: bool,
}
