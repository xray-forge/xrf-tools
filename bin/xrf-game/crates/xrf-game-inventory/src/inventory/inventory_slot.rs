use serde::Serialize;

/// Inventory slot from `[inventory]` (`slot_persistent_N`, `slot_active_N`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct InventorySlot {
  /// Whether the item in hand stays with its owner on a drop, as the bolt does (`slot_persistent_N`,
  /// `CActor::g_PerformDrop`). A drop that names the item still takes it. X-Ray also keeps the item out of trade.
  pub is_persistent: bool,
  /// Whether the item can be taken in hand (`slot_active_N`). An outfit cannot.
  pub is_active: bool,
}
