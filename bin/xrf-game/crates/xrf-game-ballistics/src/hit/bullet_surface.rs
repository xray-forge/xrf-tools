use xrf_math::glam::Vec3;

use crate::target::bullet_target::BulletTarget;

/// What a bullet's contact is: a level face with its front normal, or a body's bone shape with its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BulletSurface {
  Face { normal: Vec3 },
  Body { target: BulletTarget, center: Vec3 },
}
