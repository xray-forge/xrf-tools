/// What a shadow ray's walk through the ray model found ([`crate::ray::ray_rules::RayRules::trace`]): how much of it
/// passes, and the face that stopped it whole, if one did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RayTransmission {
  /// The product of each face's transmittance, `0` once a face stops the ray whole.
  pub(crate) transmittance: f32,
  /// The first face met that stops the ray whole, where the walk ended.
  pub(crate) occluder: Option<u32>,
}
