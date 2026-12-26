use xrf_math::glam::Vec3;

use crate::light::point::light_point::LightPoint;

/// Point to light, with its normal and the lifted origin of its shadow rays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightSamplePoint {
  pub(crate) point: Vec3,
  pub(crate) normal: Vec3,
  pub(crate) lifted: Vec3,
}

impl LightSamplePoint {
  /// Creates a point with its ray origin lifted by [`LightPoint::POINT_LIFT`].
  pub(crate) fn new(point: Vec3, normal: Vec3) -> Self {
    Self {
      point,
      normal,
      lifted: point + normal * LightPoint::POINT_LIFT,
    }
  }
}
