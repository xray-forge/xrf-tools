use xrf_game_contract::Shot;
use xrf_game_objects::ObjectId;
use xrf_game_world::RandomStreams;
use xrf_physics::PhysicsWorld;

use crate::config::ballistics_config::BallisticsConfig;
use crate::config::bullet_materials::BulletMaterials;
use crate::flight::bullet::Bullet;
use crate::hit::bullet_hit::BulletHit;
use crate::target::bullet_targets::BulletTargets;

/// What a ballistics step reads and writes, and where its hits go.
pub struct BallisticsContext<'a> {
  /// The flight's numbers and the level's materials as bullets meet them.
  pub config: &'a BallisticsConfig,
  pub materials: &'a BulletMaterials,
  /// The bullets in flight, the world's.
  pub bullets: &'a mut Vec<Bullet>,
  /// The game's random streams: each shot's dispersion and each bullet's meetings with surfaces draw their own.
  pub random: &'a mut RandomStreams,
  /// Rounds fired this tick, which fly from this step on.
  pub shots: &'a [Shot],
  /// The level the bullets fly through.
  pub physics: &'a PhysicsWorld,
  /// The bodies they meet in it.
  pub targets: &'a dyn BulletTargets,
  /// The living player among them, whom another's bullet may miss by its chance; `None` while no one living plays.
  pub player: Option<ObjectId>,
  pub hits: &'a mut Vec<BulletHit>,
}
