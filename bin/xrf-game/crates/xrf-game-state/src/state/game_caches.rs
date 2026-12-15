use std::fmt::{self, Debug, Formatter};

use xrf_game_body::HitBoxCache;
use xrf_game_collision::ShellCache;
use xrf_game_health::CreatureVisualConfigs;

use crate::spawn::game_custom_data::GameCustomData;

/// What the game reads from the tree as play asks for it, kept for the game beside the configs and left out of saves
/// and digests. The rule, after `xrf_job::ReadAhead`: an entry depends only on the tree, the played level and its key,
/// and is read when first asked, so a cold cache and a warm cache step alike.
pub struct GameCaches {
  /// The hitbox set of every visual a creature has worn, read the first time one is.
  pub hit_boxes: HitBoxCache,
  /// The shell of every visual a prop has stood in, read the first time one is.
  pub shells: ShellCache,
  /// What each visual a creature has worn gives its hits, read the first time one is.
  pub health_visuals: CreatureVisualConfigs,
  /// Every object's custom data, which death loot and supplies read.
  pub custom_data: GameCustomData,
}

impl Debug for GameCaches {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameCaches")
      .field("hit_boxes", &self.hit_boxes)
      .field("shells", &self.shells)
      .field("health_visuals", &self.health_visuals.count())
      .finish_non_exhaustive()
  }
}
