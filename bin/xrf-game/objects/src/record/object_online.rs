use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// An object's row in the online table: it is online, near enough the actor for the systems that act on online objects
/// (the world's models, physics, AI) to take it up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectOnline {
  /// The tick it went online at.
  pub since: u64,
}

impl StateDigest for ObjectOnline {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { since } = self;

    since.digest(hasher);
  }
}
