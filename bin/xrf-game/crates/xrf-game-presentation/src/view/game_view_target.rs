use crate::view::game_free_flight::GameFreeFlight;

/// Target the view follows, separate from what the player controls, as X-Ray separates `pCurrentViewEntity` from
/// `pCurrentEntity`.
///
/// Following anything but the actor sends the loop nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GameViewTarget {
  /// Actor's eyes, interpolated between the two latest ticks and facing the control rotation.
  #[default]
  Actor,
  /// Free camera, while the actor stays where it was.
  FreeCamera(GameFreeFlight),
  // todo: follow an object by id, with its eyes read from its pose in the loop's frame, once a head bone's pose
  //  reaches it.
}

impl GameViewTarget {
  /// Returns the name for agents, `actor` or `free`.
  pub fn get_name(&self) -> &'static str {
    match self {
      Self::Actor => "actor",
      Self::FreeCamera(_) => "free",
    }
  }

  /// Returns the free camera's flight, or `None` for another target.
  pub fn get_flight(&self) -> Option<&GameFreeFlight> {
    match self {
      Self::FreeCamera(flight) => Some(flight),
      Self::Actor => None,
    }
  }
}
