use crate::model::arrival::game_arrival_object::GameArrivalObject;

/// Objects of a level that come online once the player jumps there, in id order; empty when the jump finds no arrival.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameArrivalModel {
  pub objects: Vec<GameArrivalObject>,
}
