use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;

use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::level::game_visual_source::GameVisualSource;

/// Where the played level's visuals are read from, for creatures' bodies and props' shells: a level's visuals look
/// beside it first, so the same name can read otherwise on another level, and the caches read through the visuals of
/// the level played (`GameCaches::enter_level`).
pub(crate) struct GameLevelVisuals {
  /// Skeletons of the bodies' visuals and the hands' model.
  pub(crate) skeletons: Arc<dyn SkeletonSource>,
  /// Visuals props' shells are built from.
  pub(crate) shells: Arc<dyn ShellSource>,
}

impl GameLevelVisuals {
  /// Returns the visuals of `level` opened from `tree`, for skeletons and shells alike, read through the level's one
  /// cache of its visuals, which its drawn source reads too.
  pub(crate) fn of_level(level: &GameLevel, tree: &GameFileSystem) -> Self {
    let visuals: Arc<GameVisualSource> = Arc::new(GameVisualSource {
      level: Arc::clone(level.get_snapshot()),
      host: Arc::clone(tree.get_host()),
    });

    Self {
      skeletons: Arc::<GameVisualSource>::clone(&visuals),
      shells: visuals,
    }
  }
}

impl Debug for GameLevelVisuals {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.debug_struct("GameLevelVisuals").finish_non_exhaustive()
  }
}
