use xrf_math::glam::Vec3;

use crate::simulation::pool::particle_contact::ParticleContact;

/// Surface query for colliding particles, like `CObjectSpace::RayPick`. Shared by every thread that steps effects.
pub trait ParticleCollider: Send + Sync {
  /// Returns the nearest hit along a unit ray within `range`. `is_dynamic` (`dfCollisionDyn`, `rqtBoth`) includes
  /// objects as well as the level.
  fn pick(&self, origin: Vec3, direction: Vec3, range: f32, is_dynamic: bool) -> Option<ParticleContact>;
}
