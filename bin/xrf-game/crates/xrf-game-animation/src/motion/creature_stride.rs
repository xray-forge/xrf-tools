use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

/// Where a creature stood at the last step, the speed of its next step measured from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CreatureStride {
  pub(crate) position: Vec3,
  /// The registry's teleport count then: a change means the creature was placed, not moved.
  pub(crate) teleports: u64,
}

impl StateDigest for CreatureStride {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { position, teleports } = self;

    position.digest(hasher);
    teleports.digest(hasher);
  }
}
