use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::target::body_ray_hit::BodyRayHit;

/// Bodies that bullets can hit, posed and placed by the caller.
pub trait BulletTargets {
  /// Returns the bone shapes a line from `start` along `line` crosses within its length, in any order, leaving out the
  /// body of `skipped`.
  fn cast_ray(&self, start: Vec3, line: Vec3, skipped: Option<ObjectId>) -> Vec<BodyRayHit>;
}

/// No bodies.
impl BulletTargets for () {
  fn cast_ray(&self, _: Vec3, _: Vec3, _: Option<ObjectId>) -> Vec<BodyRayHit> {
    Vec::new()
  }
}
