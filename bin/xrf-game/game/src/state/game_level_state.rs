use xrf_game_objects::{StateDigest, StateHasher};
use xrf_physics::PhysicsWorld;

/// Played level as the simulation steps it, rebuilt per level: physics world and game graph level (`None` when the
/// graph has no vertices on it).
#[derive(Debug)]
pub struct GameLevelState {
  pub physics: PhysicsWorld,
  pub graph_level: Option<u8>,
}

impl StateDigest for GameLevelState {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Compared through the player it moves: no engine compares or digests a world whole.
      physics: _,
      graph_level,
    } = self;

    graph_level.digest(hasher);
  }
}
