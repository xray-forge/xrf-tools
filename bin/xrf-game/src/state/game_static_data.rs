use std::sync::Arc;

use crate::hit::game_hit_boxes::GameHitBoxes;

/// What the game reads once at its start and no step writes, left out of saves and digests: a load reads it again.
#[derive(Clone, Debug)]
pub struct GameStaticData {
  /// The bone shapes bullets meet on walking creatures, read from their visuals.
  pub hit_boxes: Arc<GameHitBoxes>,
}
