use xrf_game_contract::Hit;
use xrf_physics::PhysicsWorld;

use crate::blast::blast::Blast;
use crate::blast::blast_configs::BlastConfigs;
use crate::blast::blast_target::BlastTarget;
use crate::config::bullet_materials::BulletMaterials;

/// Inputs of a blast step, the blasts to set off and the hits it writes.
pub struct BlastContext<'a> {
  pub configs: &'a BlastConfigs,
  /// Materials of the level, which stop a blast as they stop bullets.
  pub materials: &'a BulletMaterials,
  /// Blasts to set off, all drained by the step.
  pub blasts: &'a mut Vec<Blast>,
  /// Level the blasts go off in.
  pub physics: &'a PhysicsWorld,
  /// Bodies the blasts may reach.
  pub targets: &'a [BlastTarget],
  pub hits: &'a mut Vec<Hit>,
}
