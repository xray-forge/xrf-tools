use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::motion::animation_config::AnimationConfig;
use crate::motion::motion_lead::MotionLead;
use crate::state::animation_stores::AnimationStores;

/// Per-step creature motions context: the gaits and death motions, the world's motion rows, the object registry,
/// whose online creatures and health it reads, what others have a creature play and how fast they moved it, and the
/// game's seed, which keys each death motion's draw.
pub struct CreatureMotionsContext<'a> {
  pub config: &'a AnimationConfig,
  pub stores: &'a mut AnimationStores,
  pub objects: &'a ObjectRegistry,
  /// Returns what another system has a creature play; `None` for one left to its speed and its health.
  pub find_lead: &'a dyn Fn(ObjectId) -> Option<MotionLead>,
  /// Returns the speed another system moved a creature at over the step in the level's plane, in metres a second.
  pub find_speed: &'a dyn Fn(ObjectId) -> f32,
  pub seed: u64,
}
