use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Creature row for stalkers, monsters and the actor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectCreature {
  /// Health from 0, dead, to 1; dead creatures stay online (`CSE_ALifeCreatureAbstract::can_switch_offline`).
  pub health: f32,
}

impl StateDigest for ObjectCreature {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { health } = self;

    health.digest(hasher);
  }
}
