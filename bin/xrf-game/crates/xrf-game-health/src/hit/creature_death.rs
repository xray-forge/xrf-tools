use xrf_game_objects::ObjectId;

/// Creature whose health fell to zero or below in a step, as X-Ray's `CEntityAlive::Die` reports it. The object and
/// weapon are those of the last hit on it in the tick. A creature that bled out has neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureDeath {
  pub creature: ObjectId,
  pub killer: Option<ObjectId>,
  pub weapon: Option<ObjectId>,
}
