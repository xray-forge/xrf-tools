use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// What a creature's fixed controller was told to attack: the target it aims at and the tick the order was given,
/// from which it pulls its trigger every period.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct AttackOrder {
  #[archived(required)]
  pub(crate) target: ObjectId,
  pub(crate) since: u64,
}
