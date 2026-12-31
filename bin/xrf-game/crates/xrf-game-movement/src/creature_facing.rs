use xrf_game_contract::{CreatureIntent, MovementHeading};
use xrf_game_objects::ObjectPlace;

use crate::character_body::CharacterBody;

/// Direction a creature faces.
pub struct CreatureFacing;

impl CreatureFacing {
  /// Returns the heading of a creature's `intent`, or else of its `body`, or else of its `place`.
  pub fn get_heading(
    intent: Option<&CreatureIntent>,
    body: Option<&CharacterBody>,
    place: Option<ObjectPlace>,
  ) -> MovementHeading {
    match (intent, body) {
      (Some(intent), _) => intent.heading,
      (None, Some(body)) => body.get_camera().get_heading(),
      (None, None) => place.map_or_else(MovementHeading::default, |place| {
        MovementHeading::of_angles(place.direction)
      }),
    }
  }
}
