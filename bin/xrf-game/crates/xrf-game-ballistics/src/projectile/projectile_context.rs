use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};
use xrf_physics::PhysicsWorld;

use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_definitions::ExplosionDefinitions;
use crate::projectile::projectile::Projectile;
use crate::projectile::projectile_definitions::ProjectileDefinitions;
use crate::target::bullet_targets::BulletTargets;

/// Inputs of a projectile step, and the rows and explosions it writes.
pub struct ProjectileContext<'a> {
  pub definitions: &'a ProjectileDefinitions,
  /// Explosions of the entities, one of which goes off where a projectile ends.
  pub exploding: &'a ExplosionDefinitions,
  pub projectiles: &'a mut Store<Projectile, Online>,
  /// Objects of the projectiles, with the place each flies from.
  pub objects: &'a ObjectRegistry,
  /// Level they fly through, with its props.
  pub physics: &'a PhysicsWorld,
  /// Creatures' bodies, which they bounce off.
  pub targets: &'a dyn BulletTargets,
  /// Explosions about to go off, which those of ended projectiles join.
  pub explosions: &'a mut Vec<Explosion>,
}
