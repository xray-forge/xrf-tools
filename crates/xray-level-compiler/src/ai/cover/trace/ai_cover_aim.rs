use xrf_geometry::Ray;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::ai::cover::trace::ai_cover_sector::AiCoverSector;

/// Aim of a corner node at one target (`compute_cover_value`, `xrAI/compiler_cover.cpp`).
///
/// The rays of both heights are parallel, each running from a height over the node to the same height over the target.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverAim {
  pub(crate) direction: Vector3d,
  /// Distance to the target.
  pub(crate) range: f32,
  /// Sector of the rays ([`AiCoverSector::of`]).
  pub(crate) sector: usize,
}

impl AiCoverAim {
  /// Ray heights over a node in metres for the high and low covers, `high_cover_height` and `low_cover_height`.
  pub(crate) const HEIGHTS: [f32; 2] = [1.5, 0.6];

  /// Creates the aim from a node at `base` to one at `target`.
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

  /// Returns the origin of the rays of `height` for a node at `base`.
  pub(crate) fn get_origin(base: &Vector3d, height: f32) -> Vec3 {
    Vec3::new(base.x, base.y + height, base.z)
  }

  /// Returns the ray of `height`; `base` must be the node this aim starts from.
  pub(crate) fn get_ray(&self, base: &Vector3d, height: f32) -> Ray {
    Ray::new(Self::get_origin(base, height), Vec3::from(self.direction), self.range)
  }
}
