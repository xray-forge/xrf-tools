use std::sync::Arc;

use xrf_game_collision::Obstacles;
use xrf_game_graph::LevelId;
use xrf_game_movement::MovementLadder;
use xrf_game_navigation::Crowd;
use xrf_game_volumes::VolumeIndex;
use xrf_navigation_mesh::NavigationMesh;
use xrf_physics::PhysicsWorld;

use crate::spawn::level::level_contents::LevelContents;

/// Played level as the simulation steps it, rebuilt on every level change.
#[derive(Debug)]
pub struct GameLevelState {
  /// Name of the level in the tree and the game graph. A save names its level by it and the identity, and a recording
  /// names a level change by it.
  pub name: String,
  pub physics: PhysicsWorld,
  /// Bodies of online props and creatures in the physics world, updated from the registry each step.
  pub obstacles: Obstacles,
  pub graph_level: Option<LevelId>,
  /// Navigation mesh the creatures walk on, read-only; `None` for a level without an AI map to build it from, where
  /// they stand still.
  pub navigation_mesh: Option<Arc<NavigationMesh>>,
  /// Positions of all living creatures at the start of the tick, gathered each tick.
  pub crowd: Crowd,
  /// Hash of the level's AI map, by which a save names its level.
  pub identity: u64,
  /// Contents of the level's own definition files, read-only.
  pub contents: LevelContents,
  /// Ladders from the level's climbable objects, read-only.
  pub ladders: Arc<[MovementLadder]>,
  /// Volumes of the level, such as quest zones, and the objects they belong to.
  pub volumes: VolumeIndex,
  /// Number of levels the game entered before this one, 0 on the first. It lets presentation see a level change even
  /// back to the same level.
  pub entered: u32,
}
