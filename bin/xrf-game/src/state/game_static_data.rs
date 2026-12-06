use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_body::HitBoxCache;

use crate::host::game_configs::GameConfigs;

/// What the game reads from the tree and no step decides, left out of saves and digests: a load reads it again, and
/// any run reads the same.
pub struct GameStaticData {
  /// The hitbox set of every visual a creature has worn, read the first time one is.
  pub hit_boxes: HitBoxCache,
  /// The tree's configs, which a visual's user data resolves against; `None` for a game opened over no tree, whose
  /// visuals then change no hit.
  pub configs: Option<Arc<GameConfigs>>,
}

impl Debug for GameStaticData {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameStaticData")
      .field("hit_boxes", &self.hit_boxes)
      .field("configs", &self.configs.is_some())
      .finish()
  }
}
