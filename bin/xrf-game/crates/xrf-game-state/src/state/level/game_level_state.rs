use std::sync::Arc;

use xrf_game_collision::Obstacles;
use xrf_game_movement::MovementLadder;
use xrf_game_navigation::{Crowd, NavigationGrid};
use xrf_game_volumes::VolumeIndex;
use xrf_navigation_mesh::NavigationMesh;
use xrf_physics::PhysicsWorld;

/// Played level as the simulation steps it, rebuilt on every level change.
#[derive(Debug)]
pub struct GameLevelState {
  /// Name of the level in the tree and the game graph. A save names its level by it and the identity, and a recording
  /// names a level change by it.
  pub name: String,
  pub physics: PhysicsWorld,
  /// Bodies of online props and creatures in the physics world, updated from the registry each step.
  pub obstacles: Obstacles,
  pub graph_level: Option<u8>,
  /// AI map of the level, read-only; `None` for a level without one, where creatures stand still.
  pub navigation_grid: Option<NavigationGrid>,
  /// Navigation mesh built from the AI map, read-only and shown by the tools. No creature walks on it yet.
  pub navigation_mesh: Option<Arc<NavigationMesh>>,
  /// Positions of all living creatures at the start of the tick, gathered each tick.
  pub crowd: Crowd,
  /// Hash of the level's AI map, by which a save names its level.
  pub identity: u64,
  /// Ladders from the level's climbable objects, read-only.
  pub ladders: Arc<[MovementLadder]>,
  /// Volumes of the level, such as quest zones, and the objects they belong to.
  pub volumes: VolumeIndex,
  /// Number of levels the game entered before this one, 0 on the first. It lets presentation see a level change even
  /// back to the same level.
  pub entered: u32,
}
