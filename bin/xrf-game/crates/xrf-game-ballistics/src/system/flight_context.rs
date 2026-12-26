use xrf_game_objects::ObjectId;
use xrf_physics::PhysicsWorld;
use xrf_random::RandomStream;

use crate::hit::bullet_hit::BulletHit;
use crate::target::bullet_targets::BulletTargets;

/// Inputs of one bullet's flight in a step, its random stream and the hits it writes.
pub(crate) struct FlightContext<'a> {
  pub(crate) physics: &'a PhysicsWorld,
  pub(crate) targets: &'a dyn BulletTargets,
  /// Living player, whom another creature's bullet may miss.
  pub(crate) player: Option<ObjectId>,
  /// Random stream of this bullet and tick.
  pub(crate) random: RandomStream,
  pub(crate) hits: &'a mut Vec<BulletHit>,
}
