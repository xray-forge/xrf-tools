use xrf_math::glam::{Quat, Vec3};

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

impl StateDigest for Vec3 {
  /// Writes `x`, `y`, then `z`.
  fn digest(&self, hasher: &mut StateHasher) {
    self.to_array().digest(hasher);
  }
}

impl StateDigest for Quat {
  /// Writes `x`, `y`, `z`, then `w`.
  fn digest(&self, hasher: &mut StateHasher) {
    self.to_array().digest(hasher);
  }
}
