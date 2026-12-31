use xrf_game_objects::ObjectId;

use crate::projectile::projectile_motion::ProjectileMotion;

/// Outcome of a step of the projectiles, which the caller applies to their objects. Both lists are in id order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectileStep {
  /// New place of each projectile that moved.
  pub moved: Vec<(ObjectId, ProjectileMotion)>,
  /// Projectiles that ended, whose objects are to be released.
  pub ended: Vec<ObjectId>,
}
