use xrf_math::glam::Vec3;

use crate::target::bullet_target::BulletTarget;

/// Bone shape of a body, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyPart {
  pub target: BulletTarget,
  pub center: Vec3,
}
