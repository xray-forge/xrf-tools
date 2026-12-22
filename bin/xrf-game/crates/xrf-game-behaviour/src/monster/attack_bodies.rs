use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::monster::attack_gait::AttackGait;

/// What attackers ask of their bodies before they strike or leap, answered by whoever moves them.
pub trait AttackBodies {
  /// Returns how creature `id` goes.
  fn get_gait(&self, id: ObjectId) -> AttackGait;

  /// Returns the change of velocity in m/s by which creature `id` leaps at `goal`, `haste` times as fast as the slowest
  /// jump there; `None` where it has no free way.
  ///
  /// # Errors
  ///
  /// Returns an error when a place is out of the physics world's range.
  fn find_jump(&self, id: ObjectId, goal: Vec3, haste: f32) -> XrfResult<Option<Vec3>>;
}
