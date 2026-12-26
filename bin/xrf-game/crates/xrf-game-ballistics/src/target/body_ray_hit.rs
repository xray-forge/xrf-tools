use xrf_math::glam::Vec3;

use crate::target::bullet_target::BulletTarget;

/// Bone shape a traced line crosses, at `distance` metres along the line.
///
/// `material` is the bone's game material id, and `center` the shape's centre, from which a hit's normal points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyRayHit {
  pub target: BulletTarget,
  pub distance: f32,
  pub material: u16,
  pub center: Vec3,
}
