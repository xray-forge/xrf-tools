use xrf_build_info::BuildInfo;
use xrf_game_movement::MovementCamera;
use xrf_game_state::GameLevelVisuals;
use xrf_physics::PhysicsWorld;

use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;

/// Input of a session that depends on its opened level, with the build.
pub(crate) struct GameSessionParts {
  /// Start camera of the level, where the player's movement begins.
  pub(crate) camera: MovementCamera,
  /// Visuals of the level, which the caches read until the game moves to another level.
  pub(crate) visuals: GameLevelVisuals,
  /// Physics world of the level.
  pub(crate) physics: PhysicsWorld,
  /// Build named in the session's saves.
  pub(crate) build: BuildInfo,
}

impl GameSessionParts {
  /// Creates the parts of a session on `level` of `tree` with its `physics`, run by `build`.
  pub(crate) fn of_level(level: &GameLevel, physics: PhysicsWorld, tree: &GameFileSystem, build: BuildInfo) -> Self {
    Self {
      camera: level.get_start_camera(),
      visuals: level.create_visuals(tree),
      physics,
      build,
    }
  }
}
