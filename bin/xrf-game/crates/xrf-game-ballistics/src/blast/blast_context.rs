use xrf_game_contract::Hit;
use xrf_physics::PhysicsWorld;

use crate::blast::blast::Blast;
use crate::blast::blast_configs::BlastConfigs;
use crate::blast::blast_target::BlastTarget;
use crate::config::bullet_materials::BulletMaterials;

/// What a blast step reads, the blasts it sets off and where their hits go.
pub struct BlastContext<'a> {
  pub configs: &'a BlastConfigs,
  /// The level's materials, which stop a blast as they stop bullets.
  pub materials: &'a BulletMaterials,
  /// The blasts to set off, the world's; none is left.
  pub blasts: &'a mut Vec<Blast>,
  /// The level they go off in.
  pub physics: &'a PhysicsWorld,
  /// Every body they may reach.
  pub targets: &'a [BlastTarget],
  pub hits: &'a mut Vec<Hit>,
}
