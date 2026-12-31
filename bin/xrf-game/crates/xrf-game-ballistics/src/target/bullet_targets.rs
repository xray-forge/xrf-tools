use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::target::body_ray_hit::BodyRayHit;
use crate::target::body_sweep_hit::BodySweepHit;

/// Bodies that bullets and projectiles can hit, posed and placed by the caller.
pub trait BulletTargets {
  /// Returns the bone shapes a line from `start` along `line` crosses within its length, in any order, leaving out the
  /// body of `skipped`.
  fn cast_ray(&self, start: Vec3, line: Vec3, skipped: Option<ObjectId>) -> Vec<BodyRayHit>;

  /// Returns the first face that a ball of `radius` metres touches on its way from `start` along `motion`, leaving out
  /// the body of `skipped`; `None` without one. A shape that holds the ball's centre does not count.
  fn sweep_sphere(&self, start: Vec3, radius: f32, motion: Vec3, skipped: Option<ObjectId>) -> Option<BodySweepHit>;
}

/// No bodies.
impl BulletTargets for () {
  fn cast_ray(&self, _: Vec3, _: Vec3, _: Option<ObjectId>) -> Vec<BodyRayHit> {
    Vec::new()
  }

  fn sweep_sphere(&self, _: Vec3, _: f32, _: Vec3, _: Option<ObjectId>) -> Option<BodySweepHit> {
    None
  }
}
