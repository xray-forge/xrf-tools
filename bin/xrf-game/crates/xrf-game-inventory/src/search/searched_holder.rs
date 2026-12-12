/// What a searched holder is, as the actor menu tells a box from a body: a box keeps its items in no place and may
/// refuse what is put in; a body is a dead owner, whose items keep their places and which takes what is put in its
/// ruck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchedHolder {
  /// An inventory box (`CInventoryBox`), taking items in only where `can_take` holds.
  Box { can_take: bool },
  /// A dead stalker or trader (`CInventoryOwner` no longer alive).
  Body,
}

impl SearchedHolder {
  /// Returns whether items may be put in: a box by its flag, a body always, as `deadbody_can_take` starts.
  pub fn can_take_in(self) -> bool {
    match self {
      Self::Box { can_take } => can_take,
      Self::Body => true,
    }
  }
}
