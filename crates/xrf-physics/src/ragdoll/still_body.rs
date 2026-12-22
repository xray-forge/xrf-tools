use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;

/// A body ragdolls fall against that they never move: a prop, a creature standing, one lying still.
#[derive(Clone, Copy, Debug)]
pub struct StillBody<'a> {
  pub shape: &'a ObstacleShape,
  pub place: ObstaclePlace,
}
