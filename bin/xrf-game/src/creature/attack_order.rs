use xrf_game_objects::{ObjectId, StateDigest, StateHasher};

/// What a creature's fixed controller was told to attack: the target it aims at and the tick the order was given,
/// from which it pulls its trigger every period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackOrder {
  pub target: ObjectId,
  pub since: u64,
}

impl StateDigest for AttackOrder {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { target, since } = self;

    target.digest(hasher);
    since.digest(hasher);
  }
}
