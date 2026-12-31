use std::sync::Arc;

use xrf_game_ballistics::{ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_contract::MovementHeading;
use xrf_game_graph::WorldGraph;
use xrf_game_weapons::WeaponConfigs;
use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;

/// Game the server opened, with the parts that show it.
pub struct GameServerOpened<P: GameLoadParts> {
  pub host: Arc<P::Host>,
  pub start: P::Start,
  /// Parts that show the level.
  pub level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Heading of the player at the start.
  pub heading: MovementHeading,
  pub weapons: Arc<WeaponConfigs>,
  pub explosions: Arc<ExplosionDefinitions>,
  pub projectiles: Arc<ProjectileDefinitions>,
  /// Game graph, for routes to other levels.
  pub graph: Arc<WorldGraph>,
}
