use xrf_build_info::BuildInfo;
use xrf_game_movement::MovementCamera;

use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::level::game_level_visuals::GameLevelVisuals;

/// What a session opens from that only its caller can give, besides what the simulation read (`GameSessionRead`):
/// where the level starts the camera, the level's visuals, and the build the session's saves name.
pub(crate) struct GameSessionParts {
  /// Where the level starts the camera, which movement starts at.
  pub(crate) camera: MovementCamera,
  /// The opened level's visuals, which the caches read through until the game moves to another level.
  pub(crate) visuals: GameLevelVisuals,
  /// The build running the session, which its saves name.
  pub(crate) build: BuildInfo,
}

impl GameSessionParts {
  /// Returns the parts of a session played from `level`, opened from `tree`, run by `build`: the level's start camera,
  /// and its visuals for skeletons and shells alike, read through `tree`'s host.
  pub(crate) fn of_level(level: &GameLevel, tree: &GameFileSystem, build: BuildInfo) -> Self {
    Self {
      camera: level.get_start_camera(),
      visuals: GameLevelVisuals::of_level(level, tree),
      build,
    }
  }
}
