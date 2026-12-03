use xrf_game_navigation::NavigationGrid;
use xrf_game_objects::{StateDigest, StateHasher};
use xrf_physics::PhysicsWorld;

/// Played level as the simulation steps it, rebuilt per level: physics world, game graph level (`None` when the graph
/// has no vertices on it) and navigation grid.
#[derive(Debug)]
pub struct GameLevelState {
  pub physics: PhysicsWorld,
  pub graph_level: Option<u8>,
  /// The level's AI map, read-only; `None` for a level without one, whose creatures' heights follow their targets'.
  pub navigation_grid: Option<NavigationGrid>,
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
    } = self;

    graph_level.digest(hasher);
  }
}
