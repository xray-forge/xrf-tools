use std::sync::Arc;

use xrf_game_config::ConfigSource;
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_sound::SoundRangeSource;
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_physics::PhysicsWorld;

use crate::state::game_rules::GameRules;
use crate::state::level::game_level_map::GameLevelMap;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// What a new game's state is built from beside its start: the seed its draws are keyed by, the rules it is played by,
/// where the player stands and how it moves, the run's configs and materials, its sounds, the level's visuals, physics
/// and map, and the pool bodies, shells and sounds are read on.
pub struct GameStateParts<'a> {
  pub seed: u64,
  pub rules: GameRules,
  /// The player's eye, at the level's start camera.
  pub camera: MovementCamera,
  /// How the player moves, as the request asks.
  pub mode: MovementMode,
  /// The run's configs, which the state keeps for what play reads of them.
  pub configs: Arc<dyn ConfigSource>,
  /// The run's game materials.
  pub materials: &'a GameMtlFile,
  /// Where it is read how far the run's sounds carry to creatures.
  pub sounds: Arc<dyn SoundRangeSource>,
  /// The level's visuals, for the bodies, the props' shells and the hands' model.
  pub visuals: GameLevelVisuals,
  pub physics: PhysicsWorld,
  pub map: GameLevelMap,
  pub pool: &'a Arc<ThreadPool>,
}
