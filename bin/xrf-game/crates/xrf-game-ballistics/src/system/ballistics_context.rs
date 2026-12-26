use xrf_game_contract::Shot;
use xrf_game_objects::ObjectId;
use xrf_game_world::RandomStreams;
use xrf_physics::PhysicsWorld;

use crate::config::ballistics_config::BallisticsConfig;
use crate::config::bullet_materials::BulletMaterials;
use crate::flight::bullet::Bullet;
use crate::hit::bullet_hit::BulletHit;
use crate::target::bullet_targets::BulletTargets;

/// Inputs of a ballistics step, the bullets it flies and the hits it writes.
pub struct BallisticsContext<'a> {
  /// Flight settings.
  pub config: &'a BallisticsConfig,
  /// Materials of the level as bullets meet them.
  pub materials: &'a BulletMaterials,
  /// Bullets in flight, owned by the world.
  pub bullets: &'a mut Vec<Bullet>,
  /// Random streams of the game; each shot's dispersion and each bullet's impacts draw from their own.
  pub random: &'a mut RandomStreams,
  /// Rounds fired this tick, which fly from this step on.
  pub shots: &'a [Shot],
  /// Level the bullets fly through.
  pub physics: &'a PhysicsWorld,
  /// Bodies the bullets may hit.
  pub targets: &'a dyn BulletTargets,
  /// Living player, whom another creature's bullet may miss by chance; `None` when no living player is there.
  pub player: Option<ObjectId>,
  pub hits: &'a mut Vec<BulletHit>,
}
