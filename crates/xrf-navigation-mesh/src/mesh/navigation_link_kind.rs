/// Kind of a [`crate::NavigationLink`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NavigationLinkKind {
  /// Ties a separate place to the level, such as a roof. Nobody walks across it.
  Connection,
  /// Ledge a creature steps off and cannot climb back.
  Drop,
}

impl NavigationLinkKind {
  /// Every kind, in the order a saved mesh numbers them.
  pub const ALL: [Self; 2] = [Self::Connection, Self::Drop];

  /// Most metres of height one step climbs or descends.
  pub const MAX_STEP: f32 = 1.5;
  /// Most metres a ledge drops.
  pub const MAX_DROP: f32 = 4.0;

  /// Returns the name shown to a developer.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Connection => "connection",
      Self::Drop => "drop",
    }
  }

  /// Returns the kind of a way between two neighbouring cells that rises by `rise` metres, `None` for a plain step.
  pub(crate) fn of_rise(rise: f32, is_two_way: bool) -> Option<Self> {
    if is_two_way {
      (rise.abs() > Self::MAX_STEP).then_some(Self::Connection)
    } else if (-Self::MAX_DROP..=Self::MAX_STEP).contains(&rise) {
      Some(Self::Drop)
    } else {
      Some(Self::Connection)
    }
  }
}
