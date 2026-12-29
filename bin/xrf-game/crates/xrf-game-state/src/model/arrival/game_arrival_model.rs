use crate::model::arrival::game_arrival_object::GameArrivalObject;

/// Objects of a level that come online once the player jumps there: those of the whole world in id order, then those of
/// the level alone by name. A prop that is always online is among them however far it stands. Empty when the jump finds
/// no arrival.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameArrivalModel {
  pub objects: Vec<GameArrivalObject>,
}
