use std::sync::Arc;

use xrf_game_config::ConfigSource;
use xrf_game_movement::Mover;
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_physics::PhysicsWorld;

use crate::state::game_rules::GameRules;
use crate::state::level::game_level_map::GameLevelMap;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// What a new game's state is built from beside its start: the seed its draws are keyed by, the rules it is played by,
/// the player's mover, the run's configs and materials, the level's visuals, physics and map, and the pool bodies and
/// shells are read ahead on.
pub(crate) struct GameStateParts<'a> {
  pub(crate) seed: u64,
  pub(crate) rules: GameRules,
  /// The player's movement, standing at the level's start camera in the request's mode.
  pub(crate) mover: Mover,
  /// The run's configs, which the state keeps for what play reads of them.
  pub(crate) configs: Arc<dyn ConfigSource>,
  /// The run's game materials.
  pub(crate) materials: &'a GameMtlFile,
  /// The level's visuals, for the bodies, the props' shells and the hands' model.
  pub(crate) visuals: GameLevelVisuals,
  pub(crate) physics: PhysicsWorld,
  pub(crate) map: GameLevelMap,
  pub(crate) pool: &'a Arc<ThreadPool>,
}
