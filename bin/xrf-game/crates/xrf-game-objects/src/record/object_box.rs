use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Inventory box row (`CSE_ALifeInventoryBox`): whether it opens and whether items may be put in, as its spawn packet
/// gives them and scripts set them (`set_closed`, `set_can_take`). What it holds is the registry's children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectBox {
  /// Whether items may be put in (`m_can_take`); what it holds may always be taken out.
  pub can_take: bool,
  /// Whether it refuses to open (`m_closed`).
  pub is_closed: bool,
}

impl Default for ObjectBox {
  /// Open and taking, as `CInventoryBox` starts.
  fn default() -> Self {
    Self {
      can_take: true,
      is_closed: false,
    }
  }
}

impl StateDigest for ObjectBox {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { can_take, is_closed } = self;

    can_take.digest(hasher);
    is_closed.digest(hasher);
  }
}
