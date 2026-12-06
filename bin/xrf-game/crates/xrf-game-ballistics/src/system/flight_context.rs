use xrf_physics::PhysicsWorld;
use xrf_random::RandomStream;

use crate::hit::bullet_hit::BulletHit;
use crate::target::bullet_targets::BulletTargets;

/// What flying one bullet a step reads, draws from and tells.
pub(crate) struct FlightContext<'a> {
  pub(crate) physics: &'a PhysicsWorld,
  pub(crate) targets: &'a dyn BulletTargets,
  /// The flying bullet's own stream this tick.
  pub(crate) random: RandomStream,
  pub(crate) hits: &'a mut Vec<BulletHit>,
}
