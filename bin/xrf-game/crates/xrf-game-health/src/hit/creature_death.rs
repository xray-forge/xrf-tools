use xrf_game_objects::ObjectId;

/// A creature whose health a step took to zero or below, as `CEntityAlive::Die` tells its killer: the creature, and the
/// object and weapon of the tick's last hit on it; neither for one that bled out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureDeath {
  pub creature: ObjectId,
  pub killer: Option<ObjectId>,
  pub weapon: Option<ObjectId>,
}
