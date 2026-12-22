use std::sync::Arc;

use xrf_game_collision::Obstacles;
use xrf_game_movement::MovementLadder;
use xrf_game_navigation::{Crowd, NavigationGrid};
use xrf_physics::PhysicsWorld;

/// Played level as the simulation steps it, rebuilt per level: its name, physics world, the obstacles online objects
/// stand as in it, game graph level (`None` when the graph has no vertices on it), navigation grid, crowd, ladders and
/// how many levels the game entered before it.
#[derive(Debug)]
pub struct GameLevelState {
  /// The level's name in the tree and the game graph, which a save names its level by beside its identity and a
  /// recording keeps a level change by.
  pub name: String,
  pub physics: PhysicsWorld,
  /// The bodies online props and creatures stand as in the physics world, made what the registry stands each step.
  pub obstacles: Obstacles,
  pub graph_level: Option<u8>,
  /// The level's AI map, read-only; `None` for a level without one, whose creatures stand.
  pub navigation_grid: Option<NavigationGrid>,
  /// Where every living creature stood as the tick began, gathered anew each tick.
  pub crowd: Crowd,
  /// The level's identity, the hash of its AI map, which a save names its level by.
  pub identity: u64,
  /// The level's ladders from its climbable objects, read-only.
  pub ladders: Arc<[MovementLadder]>,
  /// Levels the game entered before this one, 0 on the level it started on; set as the level is entered, so a frame
  /// tells presentation a level change even back to the same level.
  pub entered: u32,
}
