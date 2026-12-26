use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;

/// Sources of the played level's visuals, for creatures' bodies and props' shells.
///
/// A level's visuals are looked up beside it first, so a name can mean another model on another level; the caches
/// switch sources with the level (`GameCaches::enter_level`).
pub struct GameLevelVisuals {
  /// Skeletons of the bodies' visuals and of the hands' model.
  pub skeletons: Arc<dyn SkeletonSource>,
  /// Visuals that props' shells are built from.
  pub shells: Arc<dyn ShellSource>,
}

impl Debug for GameLevelVisuals {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.debug_struct("GameLevelVisuals").finish_non_exhaustive()
  }
}
