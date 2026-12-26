/// Result of tracing a shadow ray ([`crate::ray::ray_rules::RayRules::trace`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RayTransmission {
  /// Product of the crossed faces' transmittances, 0 once a face blocks the ray.
  pub(crate) transmittance: f32,
  /// Face that blocked the ray, if any.
  pub(crate) occluder: Option<u32>,
}
