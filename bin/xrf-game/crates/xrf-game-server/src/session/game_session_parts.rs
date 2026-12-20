use xrf_build_info::BuildInfo;
use xrf_game_movement::MovementCamera;
use xrf_game_state::GameLevelVisuals;
use xrf_physics::PhysicsWorld;

use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;

/// What a session opens from that only its caller can give, besides what the simulation read (`GameSessionRead`):
/// where the level starts the camera, the level's visuals and physics, and the build the session's saves name.
pub(crate) struct GameSessionParts {
  /// Where the level starts the camera, which movement starts at.
  pub(crate) camera: MovementCamera,
  /// The opened level's visuals, which the caches read through until the game moves to another level.
  pub(crate) visuals: GameLevelVisuals,
  /// The level's physics world, read over its collision form.
  pub(crate) physics: PhysicsWorld,
  /// The build running the session, which its saves name.
  pub(crate) build: BuildInfo,
}

impl GameSessionParts {
  /// Returns the parts of a session played from `level`, opened from `tree`, run by `build`: the level's start camera,
  /// its visuals for skeletons and shells alike, read through `tree`'s host, and its `physics`.
  pub(crate) fn of_level(level: &GameLevel, physics: PhysicsWorld, tree: &GameFileSystem, build: BuildInfo) -> Self {
    Self {
      camera: level.get_start_camera(),
      visuals: level.create_visuals(tree),
      physics,
      build,
    }
  }
}
