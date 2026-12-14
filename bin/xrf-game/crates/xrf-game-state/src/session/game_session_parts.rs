use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;
use xrf_game_movement::MovementCamera;

use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::level::game_visual_source::GameVisualSource;

/// What a session opens from that only its caller can give, besides what the simulation read (`GameSessionRead`):
/// where the level starts the camera, the level's visuals, and the build the session's saves name.
pub struct GameSessionParts {
  /// Where the level starts the camera, which movement starts at.
  pub camera: MovementCamera,
  /// Skeletons of the bodies' visuals and the hands' model.
  pub skeletons: Arc<dyn SkeletonSource>,
  /// Visuals props' shells are built from.
  pub shells: Arc<dyn ShellSource>,
  /// The build running the session, which its saves name.
  pub build: BuildInfo,
}

impl GameSessionParts {
  /// Returns the parts of a session played from `level`, opened from `tree`, run by `build`: the level's start camera,
  /// and its visuals for skeletons and shells alike, read through `tree`'s host for the whole session.
  pub fn of_level(level: &GameLevel, tree: &GameFileSystem, build: BuildInfo) -> Self {
    let visuals: Arc<GameVisualSource> = Arc::new(GameVisualSource {
      level: Arc::clone(level.get_snapshot()),
      host: Arc::clone(tree.get_host()),
    });

    Self {
      camera: level.get_start_camera(),
      skeletons: Arc::<GameVisualSource>::clone(&visuals),
      shells: visuals,
      build,
    }
  }
}
