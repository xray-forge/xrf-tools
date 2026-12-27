use xrf_game_serialization::StateSerialize;

/// Inventory box row (`CSE_ALifeInventoryBox`), read from the spawn packet and changed by scripts. Its contents are its
/// children in the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ObjectBox {
  /// Whether items may be put in (`m_can_take`); taking out is always allowed.
  pub can_take: bool,
  /// Whether the box refuses to open (`m_closed`).
  pub is_closed: bool,
}

impl Default for ObjectBox {
  /// Returns an open box that accepts items, as `CInventoryBox` starts.
  fn default() -> Self {
    Self {
      can_take: true,
      is_closed: false,
    }
  }
}
