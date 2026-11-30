use crate::view::game_free_flight::GameFreeFlight;

/// What the view follows: whose eyes each drawn frame looks through, apart from who the player controls, which stays the
/// loop's and the actor's, as X-Ray keeps the entity it draws the view of (`pCurrentViewEntity`) apart from the one it
/// controls (`pCurrentEntity`). Following anything but the actor sends the loop nothing.
///
/// The shape is for more kinds than these: an object by id, whose eyes are read from its pose in the loop's frame (a
/// creature's view, once a head bone's pose reaches the frame), is a third, added here and where `GameViewpoint` asks
/// each kind for its camera, and no reader of the camera changes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GameFollowed {
  /// The actor's eyes: the camera between the two latest ticks at the frame's instant, facing the look.
  #[default]
  Actor,
  /// A free camera flying apart from the actor, which stands where it was.
  FreeCamera(GameFreeFlight),
}

impl GameFollowed {
  /// The kind's name as an agent reads it: `actor` or `free`, as the bridge's `pose` takes it.
  pub fn get_name(&self) -> &'static str {
    match self {
      Self::Actor => "actor",
      Self::FreeCamera(_) => "free",
    }
  }

  /// The free camera's flight, none while the view follows anything else.
  pub fn get_flight(&self) -> Option<&GameFreeFlight> {
    match self {
      Self::FreeCamera(flight) => Some(flight),
      Self::Actor => None,
    }
  }
}
