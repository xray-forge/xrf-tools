use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;

/// Body that ragdolls fall against and never move: a prop, a standing creature or a body lying still.
#[derive(Clone, Copy, Debug)]
pub struct StillBody<'a> {
  pub shape: &'a ObstacleShape,
  pub place: ObstaclePlace,
}
