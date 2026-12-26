use std::sync::Arc;

use xrf_game_contract::MovementHeading;
use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;

/// Level the running game entered, with the parts that show it.
pub struct GameServerEntered<P: GameLoadParts> {
  /// Game graph level name.
  pub name: String,
  /// Parts that show the level.
  pub level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Heading of the player on arrival, which the view must turn to so the view and the walk agree.
  pub heading: MovementHeading,
}
