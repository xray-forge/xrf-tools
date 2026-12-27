use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// Source of the last hit on a creature, X-Ray's `GetWhoHitLastTime`, which its death names.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub struct LastHit {
  #[archived(required)]
  pub owner: ObjectId,
  pub weapon: Option<ObjectId>,
}
