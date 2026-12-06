use std::sync::Arc;

use xrf_game_movement::MovementLadder;
use xrf_game_navigation::NavigationGrid;
use xrf_game_objects::{StateDigest, StateHasher};
use xrf_physics::PhysicsWorld;

/// Played level as the simulation steps it, rebuilt per level: physics world, game graph level (`None` when the graph
/// has no vertices on it), navigation grid, ladders and how many levels the game entered before it.
#[derive(Debug)]
pub struct GameLevelState {
  pub physics: PhysicsWorld,
  pub graph_level: Option<u8>,
  /// The level's AI map, read-only; `None` for a level without one, whose creatures' heights follow their targets'.
  pub navigation_grid: Option<NavigationGrid>,
  /// The level's ladders from its climbable objects, read-only.
  pub ladders: Arc<[MovementLadder]>,
  /// Levels the game entered before this one, 0 on the level it started on; set as the level is entered, so a frame
  /// tells presentation a level change even back to the same level.
  pub entered: u32,
}

impl StateDigest for GameLevelState {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Compared through the player it moves: no engine compares or digests a world whole.
      physics: _,
      graph_level,
      // Read from the level's files at its open and never written, like the physics world's collision: compared
      // through the places of the creatures it stands.
      navigation_grid: _,
      // The spawn's, fixed for the level: compared through the player climbing them.
      ladders: _,
      entered,
    } = self;

    graph_level.digest(hasher);
    entered.digest(hasher);
  }
}
