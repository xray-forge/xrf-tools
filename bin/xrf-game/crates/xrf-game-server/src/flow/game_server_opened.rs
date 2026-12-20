use std::sync::Arc;

use xrf_game_contract::MovementHeading;
use xrf_game_graph::GameGraph;
use xrf_game_weapons::WeaponConfigs;
use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;

/// A game the server opened, as a run showing it takes it over: the run's host, the parts read beside the opening,
/// the level's environment, where the player faces, the weapons' configs the player's hands draw and the game graph.
pub struct GameServerOpened<P: GameLoadParts> {
  pub host: Arc<P::Host>,
  pub start: P::Start,
  /// What the level is shown by.
  pub level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Where the player faces as the game starts.
  pub heading: MovementHeading,
  pub weapons: Arc<WeaponConfigs>,
  /// The game graph, which a run showing the game finds the player's way to other levels on.
  pub graph: Arc<GameGraph>,
}
