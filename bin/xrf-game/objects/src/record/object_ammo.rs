use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Ammo box row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectAmmo {
  /// Rounds left; an empty box stays online (`CSE_ALifeItemAmmo::can_switch_offline`).
  pub rounds: u16,
}

impl StateDigest for ObjectAmmo {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { rounds } = self;

    rounds.digest(hasher);
  }
}
