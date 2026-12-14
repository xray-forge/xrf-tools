use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;
use xrf_game_movement::MovementCamera;
use xrf_physics::PhysicsWorld;

use crate::host::game_host::GameHost;
use crate::session::game_level_map::GameLevelMap;
use crate::session::game_session_recording::GameSessionRecording;
use crate::spawn::game_start::GameStart;

/// What a session opens from that only the reads around it can give: the run's host, the new game's start, where the
/// level starts the camera, the level's visuals, physics and map, the build the session's saves name, and the replay
/// and recording opened before the level was read.
pub(crate) struct GameSessionParts {
  /// The run's tree, configs and materials.
  pub(crate) host: Arc<GameHost>,
  pub(crate) start: GameStart,
  /// Where the level starts the camera, which movement starts at.
  pub(crate) camera: MovementCamera,
  /// Skeletons of the bodies' visuals and the hands' model.
  pub(crate) skeletons: Arc<dyn SkeletonSource>,
  /// Visuals props' shells are built from.
  pub(crate) shells: Arc<dyn ShellSource>,
  pub(crate) physics: PhysicsWorld,
  pub(crate) map: GameLevelMap,
  /// The build running the session, which its saves name.
  pub(crate) build: BuildInfo,
  pub(crate) recording: GameSessionRecording,
}
