use std::sync::Arc;

use xray_gamemtl::GameMtlFile;
use xrf_game_config::ConfigSource;
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_sound::SoundRangeSource;
use xrf_job::parallel::ThreadPool;
use xrf_physics::PhysicsWorld;

use crate::state::game_rules::GameRules;
use crate::state::level::game_level_map::GameLevelMap;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// Inputs of a new game's state besides its start.
pub struct GameStateParts<'a> {
  pub seed: u64,
  pub rules: GameRules,
  /// Eye of the player, at the level's start camera.
  pub camera: MovementCamera,
  /// Movement mode of the player, from the request.
  pub mode: MovementMode,
  /// Configs of the run, kept by the state for reads in play.
  pub configs: Arc<dyn ConfigSource>,
  /// Game materials of the run.
  pub materials: &'a GameMtlFile,
  /// Source of the distances at which creatures hear sounds.
  pub sounds: Arc<dyn SoundRangeSource>,
  /// Visuals of the level, for bodies, props' shells and the hands' model.
  pub visuals: GameLevelVisuals,
  pub physics: PhysicsWorld,
  pub map: GameLevelMap,
  /// Pool that reads bodies, shells and sounds.
  pub pool: &'a Arc<ThreadPool>,
}
