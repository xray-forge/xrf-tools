use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;
use xrf_game_movement::MovementCamera;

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
