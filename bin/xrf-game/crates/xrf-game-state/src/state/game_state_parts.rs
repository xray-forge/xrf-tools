use std::sync::Arc;

use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;
use xrf_game_movement::Mover;
use xrf_job::parallel::ThreadPool;
use xrf_physics::PhysicsWorld;

use crate::host::game_host::GameHost;
use crate::session::game_level_map::GameLevelMap;
use crate::state::game_rules::GameRules;

/// What a new game's state is built from beside its start: the seed its draws are keyed by, the rules it is played by,
/// the player's mover, the run's configs and materials, the level's visuals, physics and map, and the pool bodies and
/// shells are read ahead on.
pub(crate) struct GameStateParts<'a> {
  pub(crate) seed: u64,
  pub(crate) rules: GameRules,
  /// The player's movement, standing at the level's start camera in the request's mode.
  pub(crate) mover: Mover,
  /// The run's tree, configs and materials.
  pub(crate) host: &'a Arc<GameHost>,
  /// Skeletons of the bodies' visuals and the hands' model.
  pub(crate) skeletons: Arc<dyn SkeletonSource>,
  /// Visuals props' shells are built from.
  pub(crate) shells: Arc<dyn ShellSource>,
  pub(crate) physics: PhysicsWorld,
  pub(crate) map: GameLevelMap,
  pub(crate) pool: &'a Arc<ThreadPool>,
}
