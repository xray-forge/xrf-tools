use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::motion::animation_config::AnimationConfig;
use crate::motion::motion_lead::MotionLead;
use crate::state::animation_stores::AnimationStores;

/// Data for a step of the creature motions. The game's seed keys the draw of each death motion.
pub struct CreatureMotionsContext<'a> {
  pub config: &'a AnimationConfig,
  pub stores: &'a mut AnimationStores,
  pub objects: &'a ObjectRegistry,
  /// Returns the motion that another system gives a creature, or `None` for one that follows its speed and health.
  pub find_lead: &'a dyn Fn(ObjectId) -> Option<MotionLead>,
  /// Returns the horizontal speed at which another system moved a creature over the step, in metres a second.
  pub find_speed: &'a dyn Fn(ObjectId) -> f32,
  pub seed: u64,
}
