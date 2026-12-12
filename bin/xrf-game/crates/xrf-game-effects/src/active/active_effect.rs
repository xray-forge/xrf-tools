use std::time::Duration;

use xrf_game_objects::{StateDigest, StateHasher};

use crate::definition::effect_id::EffectId;

/// One effect on a creature, Unreal's `FActiveGameplayEffect`: what it is, the stable key of what put it on (an item's
/// section), the real time it has left (`None` until its source takes it off) and how many times it stacks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActiveEffect {
  pub effect: EffectId,
  pub source: String,
  pub remaining: Option<Duration>,
  pub stacks: u16,
}

impl StateDigest for ActiveEffect {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      effect,
      source,
      remaining,
      stacks,
    } = self;

    effect.digest(hasher);
    source.digest(hasher);
    remaining.digest(hasher);
    stacks.digest(hasher);
  }
}
