use xrf_math::glam::Vec4;

use crate::scene::static_scene::draw::static_sight::StaticSight;

/// A bounding sphere in the world and what drawn within it by passes of their own comes into sight, tested against a
/// view's frustum.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSightSphere {
  pub sphere: Vec4,
  pub sight: StaticSight,
}
