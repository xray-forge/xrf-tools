use xrf_collections::HashSet;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_world::{Persistent, Store};
use xrf_physics::PhysicsWorld;

use crate::obstacle::obstacles::Obstacles;
use crate::rigid::rigid_body::RigidBody;
use crate::shell::shell_cache::ShellCache;

/// State that the falls of loose objects borrow.
pub struct RigidBodiesContext<'a> {
  pub time: LoopTime,
  /// Motion of each object that falls.
  pub bodies: &'a mut Store<RigidBody, Persistent>,
  pub objects: &'a mut ObjectRegistry,
  /// Props they fall on, synced this tick. A drop does not read them.
  pub obstacles: &'a Obstacles,
  /// Entities whose objects stand solid.
  pub solids: &'a HashSet<EntityName>,
  pub shells: &'a mut ShellCache,
  pub physics: &'a PhysicsWorld,
  /// Returns the mass of an object in kilograms.
  pub get_mass: &'a (dyn Fn(&ObjectRegistry, ObjectId) -> f32 + Sync),
  /// Returns whether an object moves by a system of its own, as a projectile does, and so never falls here.
  pub is_moved: &'a (dyn Fn(ObjectId) -> bool + Sync),
}
