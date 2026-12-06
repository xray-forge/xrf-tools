use xrf_math::glam::Vec3;

use crate::target::bullet_target::BulletTarget;

/// A bone shape a traced line crosses: the body part, how far along the line it enters, the bone's game material id
/// and the shape's centre, from which a hit's normal runs to the point met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyRayHit {
  pub target: BulletTarget,
  pub distance: f32,
  pub material: u16,
  pub center: Vec3,
}
