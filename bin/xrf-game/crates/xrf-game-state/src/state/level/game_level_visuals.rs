use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;

/// Where the played level's visuals are read from, for creatures' bodies and props' shells: a level's visuals look
/// beside it first, so the same name can read otherwise on another level, and the caches read through the visuals of
/// the level played (`GameCaches::enter_level`).
pub struct GameLevelVisuals {
  /// Skeletons of the bodies' visuals and the hands' model.
  pub(crate) skeletons: Arc<dyn SkeletonSource>,
  /// Visuals props' shells are built from.
  pub(crate) shells: Arc<dyn ShellSource>,
}

impl Debug for GameLevelVisuals {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.debug_struct("GameLevelVisuals").finish_non_exhaustive()
  }
}
