use std::time::Duration;

use xrf_game_serialization::StateSerialize;

use crate::definition::effect_id::EffectId;

/// Effect on a creature, like Unreal's `FActiveGameplayEffect`.
///
/// The source is the stable key of what put it on, such as an item's section. `None` as the remaining real time lasts
/// until the source takes the effect off.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ActiveEffect {
  #[state(required)]
  pub effect: EffectId,
  pub source: String,
  pub remaining: Option<Duration>,
  pub stacks: u16,
}
