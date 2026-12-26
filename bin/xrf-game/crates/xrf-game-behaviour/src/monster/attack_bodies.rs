use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::monster::attack_gait::AttackGait;

/// Movement state and possible leaps of attackers' bodies.
pub trait AttackBodies {
  /// Returns the movement state of creature `id`.
  fn get_gait(&self, id: ObjectId) -> AttackGait;

  /// Returns the change of velocity in m/s for creature `id` to leap to `goal`, or `None` when its way is not free.
  ///
  /// `haste` is a factor on the speed of the slowest jump that gets there.
  ///
  /// # Errors
  ///
  /// Returns an error when a place is outside the physics world's range.
  fn find_jump(&self, id: ObjectId, goal: Vec3, haste: f32) -> XrfResult<Option<Vec3>>;
}
