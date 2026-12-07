use xrf_game_objects::ObjectRegistry;

use crate::motion::animation_config::AnimationConfig;
use crate::state::animation_stores::AnimationStores;

/// Per-step creature motions context: the gaits and death motions, the world's motion rows, the object registry,
/// whose online creatures, places and health it reads, and the game's seed, which keys each death motion's draw.
pub struct CreatureMotionsContext<'a> {
  pub config: &'a AnimationConfig,
  pub stores: &'a mut AnimationStores,
  pub objects: &'a ObjectRegistry,
  pub seed: u64,
}
