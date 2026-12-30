use crate::slot::xray_slot::XraySlot;

/// Slot that some item of the tree fits, with what the tree says of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportedSlot {
  pub(crate) slot: XraySlot,
  /// Whether its item can be taken in hand (`slot_active_N`).
  pub(crate) is_drawn: bool,
  /// Whether its item stays in hand on a drop (`slot_persistent_N`).
  pub(crate) is_kept_on_drop: bool,
  /// Whether a taken item of its own equip type goes into it.
  pub(crate) is_filled: bool,
}
