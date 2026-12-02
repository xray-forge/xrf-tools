use crate::view::game_free_flight::GameFreeFlight;

/// View target: whose eyes each frame looks through, separate from what the player controls, as X-Ray separates
/// `pCurrentViewEntity` from `pCurrentEntity`. Following anything but the actor sends the loop nothing. A new kind is
/// added here and where `GameCameraManager` asks each kind for its camera.
// todo: follow an object by id, its eyes read from its pose in the loop's frame, once a head bone's pose reaches it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GameViewTarget {
  /// Actor eyes: the camera between the two latest ticks at the frame instant, facing the control rotation.
  #[default]
  Actor,
  /// Free camera flying apart from the actor, which stays where it was.
  FreeCamera(GameFreeFlight),
}

impl GameViewTarget {
  /// Returns the kind name agents read: `actor` or `free`, as bridge `pose` takes it.
  pub fn get_name(&self) -> &'static str {
    match self {
      Self::Actor => "actor",
      Self::FreeCamera(_) => "free",
    }
  }

  /// Returns the free camera flight; `None` while the view follows anything else.
  pub fn get_flight(&self) -> Option<&GameFreeFlight> {
    match self {
      Self::FreeCamera(flight) => Some(flight),
      Self::Actor => None,
    }
  }
}
