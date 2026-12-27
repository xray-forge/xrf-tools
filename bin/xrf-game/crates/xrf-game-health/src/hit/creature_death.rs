use xrf_game_objects::ObjectId;

/// Creature whose health fell to zero or below in a step, as X-Ray's `CEntityAlive::Die` reports it. The killer and the
/// weapon are those of the last hit on it, whatever took its health: a creature that bled out names who shot it. One
/// never hit since it came online has neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureDeath {
  pub creature: ObjectId,
  pub killer: Option<ObjectId>,
  pub weapon: Option<ObjectId>,
}
