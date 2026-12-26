use xrf_math::glam::Vec4;

use crate::scene::static_scene::draw::static_sight::StaticSight;

/// World bounding sphere of something drawn by its own passes, with the parts it brings into sight.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSightSphere {
  pub sphere: Vec4,
  pub sight: StaticSight,
}
