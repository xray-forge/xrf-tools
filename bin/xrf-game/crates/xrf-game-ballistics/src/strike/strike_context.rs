use xrf_physics::PhysicsWorld;

use crate::config::bullet_materials::BulletMaterials;
use crate::target::bullet_targets::BulletTargets;

/// Data that the strikes of a tick read.
#[derive(Clone, Copy)]
pub struct StrikeContext<'a> {
  pub materials: &'a BulletMaterials,
  /// Level that strikes do not pass.
  pub physics: &'a PhysicsWorld,
  pub targets: &'a dyn BulletTargets,
}
