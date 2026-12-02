use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Online row: the object is near enough the actor for online systems (models, physics, AI).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectOnline {
  /// Tick it went online.
  pub since: u64,
}

impl StateDigest for ObjectOnline {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { since } = self;

    since.digest(hasher);
  }
}
