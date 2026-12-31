use xrf_math::glam::Vec3;

/// Contact of a projectile with a surface or a body on its way through a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ProjectileContact {
  /// Share of the way before it.
  pub(crate) fraction: f32,
  /// Unit normal of the surface, against the way.
  pub(crate) normal: Vec3,
  /// Whether it is ground to lie on: a face of the level or a prop, not a creature that may walk off.
  pub(crate) is_ground: bool,
}
