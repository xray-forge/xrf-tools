use xrf_geometry::Ray;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::ai::cover::trace::ai_cover_sector::AiCoverSector;

/// A corner node's aim at one of its targets, as `compute_cover_value` (`xrAI/compiler_cover.cpp`) divides it: the rays
/// of both its heights run alongside each other, from a height over the node toward the same height over the target.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverAim {
  pub(crate) direction: Vector3d,
  /// How far the target lies.
  pub(crate) range: f32,
  /// The sector the rays fall in ([`AiCoverSector::of`]).
  pub(crate) sector: usize,
}

impl AiCoverAim {
  /// The heights a corner node's rays leave from for its high and low covers, `high_cover_height` and
  /// `low_cover_height`.
  pub(crate) const HEIGHTS: [f32; 2] = [1.5, 0.6];

  /// The aim from a node standing at `base` at one standing at `target`.
  pub(crate) fn new(base: &Vector3d, target: &Vector3d) -> Self {
    let offset: Vector3d = target - base;
    let range: f32 = offset.length();
    let direction: Vector3d = &offset / range;

    Self {
      direction,
      range,
      sector: AiCoverSector::of(&direction),
    }
  }

  /// Where the rays of `height` leave a node standing at `base`.
  pub(crate) fn get_origin(base: &Vector3d, height: f32) -> Vec3 {
    Vec3::new(base.x, base.y + height, base.z)
  }

  /// The ray of `height` from the node standing at `base`, the one aimed from.
  pub(crate) fn get_ray(&self, base: &Vector3d, height: f32) -> Ray {
    Ray::new(Self::get_origin(base, height), Vec3::from(self.direction), self.range)
  }
}
