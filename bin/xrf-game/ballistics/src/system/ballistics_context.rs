use xrf_physics::PhysicsWorld;

use crate::hit::bullet_hit::BulletHit;
use crate::shot::bullet_shot::BulletShot;
use crate::target::bullet_targets::BulletTargets;

/// What a ballistics step reads and where its hits go.
pub struct BallisticsContext<'a> {
  /// Game seed, keying the draws of dispersion and of what a bullet does meeting a surface.
  pub seed: u64,
  /// Rounds fired this tick, which fly from this step on.
  pub shots: &'a [BulletShot],
  /// The level the bullets fly through.
  pub physics: &'a PhysicsWorld,
  /// The bodies they meet in it.
  pub targets: &'a dyn BulletTargets,
  pub hits: &'a mut Vec<BulletHit>,
}
