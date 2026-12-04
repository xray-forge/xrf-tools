use xrf_physics::PhysicsWorld;
use xrf_random::RandomStream;

use crate::hit::bullet_hit::BulletHit;

/// What flying one bullet a step reads, draws from and tells.
pub(crate) struct FlightContext<'a> {
  pub(crate) physics: &'a PhysicsWorld,
  pub(crate) random: &'a mut RandomStream,
  pub(crate) hits: &'a mut Vec<BulletHit>,
}
