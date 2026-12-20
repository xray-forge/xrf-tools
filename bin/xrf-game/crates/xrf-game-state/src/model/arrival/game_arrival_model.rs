use crate::model::arrival::game_arrival_object::GameArrivalObject;

/// The objects of a level that A-Life's switch takes online once the player jumps there, in the registry's order;
/// empty where the jump finds no arrival.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameArrivalModel {
  pub objects: Vec<GameArrivalObject>,
}
