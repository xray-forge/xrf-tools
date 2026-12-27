use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

/// Source of the last hit on a creature, X-Ray's `GetWhoHitLastTime`, which its death names.
#[derive(Clone, Copy, Debug, Eq, PartialEq, StateSerialize)]
pub struct LastHit {
  #[state(required)]
  pub owner: ObjectId,
  pub weapon: Option<ObjectId>,
}
