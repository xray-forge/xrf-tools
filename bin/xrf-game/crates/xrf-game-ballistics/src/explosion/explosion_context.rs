use xrf_game_contract::{DamageTypes, Hit, SoundCue};
use xrf_game_world::RandomStreams;
use xrf_physics::PhysicsWorld;

use crate::config::bullet_materials::BulletMaterials;
use crate::explosion::blast_target::BlastTarget;
use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_definitions::ExplosionDefinitions;
use crate::flight::bullet::Bullet;

/// Inputs of an explosion step, the explosions to set off, and what it writes: hits, bullets, sounds and the
/// explosions that went off.
pub struct ExplosionContext<'a> {
  pub definitions: &'a ExplosionDefinitions,
  /// Damage types of the game, one of which each blast names.
  pub damage_types: &'a DamageTypes,
  /// Materials of the level, which stop a blast as they stop bullets.
  pub materials: &'a BulletMaterials,
  /// Explosions to set off, all drained by the step.
  pub explosions: &'a mut Vec<Explosion>,
  /// Random streams of the game; each explosion draws the directions of its fragments from its own.
  pub random: &'a mut RandomStreams,
  /// Level the explosions go off in.
  pub physics: &'a PhysicsWorld,
  /// Bodies the blasts may reach.
  pub targets: &'a [BlastTarget],
  /// Hits of the blasts.
  pub hits: &'a mut Vec<Hit>,
  /// Bullets in flight, which the fragments join.
  pub bullets: &'a mut Vec<Bullet>,
  /// Sounds of the explosions.
  pub cues: &'a mut Vec<SoundCue>,
  /// Explosions that went off.
  pub exploded: &'a mut Vec<Explosion>,
}
