use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::target::body_ray_hit::BodyRayHit;

/// The bodies bullets meet, the caller's to pose and place: answers the bone shapes a line crosses.
pub trait BulletTargets {
  /// The bone shapes the line `(start, along)` crosses, from `start` no farther than `along`'s length, in any order;
  /// the body of `skipped` is left out.
  fn cast_ray(&self, line: (Vec3, Vec3), skipped: Option<ObjectId>) -> Vec<BodyRayHit>;
}

/// No bodies: every line crosses none.
impl BulletTargets for () {
  fn cast_ray(&self, _: (Vec3, Vec3), _: Option<ObjectId>) -> Vec<BodyRayHit> {
    Vec::new()
  }
}
