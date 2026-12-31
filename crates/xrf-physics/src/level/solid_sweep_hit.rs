use xrf_math::glam::Vec3;

/// Surface a swept sphere stops at, from [`crate::PhysicsWorld::sweep_solid_sphere`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidSweepHit {
  /// Share of the sweep the sphere moves before it touches the surface, from 0 to 1.
  pub fraction: f32,
  /// Unit normal of the surface, against the sweep.
  pub normal: Vec3,
}
