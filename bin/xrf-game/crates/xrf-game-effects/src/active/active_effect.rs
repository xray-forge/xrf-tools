use std::time::Duration;

use xrf_game_objects::Archived;

use crate::definition::effect_id::EffectId;

/// One effect on a creature, Unreal's `FActiveGameplayEffect`: what it is, the stable key of what put it on (an item's
/// section), the real time it has left (`None` until its source takes it off) and how many times it stacks.
#[derive(Clone, Debug, Eq, PartialEq, Archived)]
pub struct ActiveEffect {
  #[archived(required)]
  pub effect: EffectId,
  pub source: String,
  pub remaining: Option<Duration>,
  pub stacks: u16,
}
