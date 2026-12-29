/// Kind of a searched holder. The items in a box have no place, and those of a body keep theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchedHolder {
  /// Inventory box (`CInventoryBox`). It accepts items only if `can_take` is set.
  Box { can_take: bool },
  /// Dead creature with an inventory (`CInventoryOwner`). Items put in go to its ruck.
  Body,
}

impl SearchedHolder {
  /// Returns whether the holder accepts items. A body always does (`deadbody_can_take`).
  pub fn can_take_in(self) -> bool {
    match self {
      Self::Box { can_take } => can_take,
      Self::Body => true,
    }
  }
}
