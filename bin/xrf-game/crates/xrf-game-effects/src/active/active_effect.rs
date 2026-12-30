use xrf_game_serialization::StateSerialize;

use crate::active::effect_end::EffectEnd;
use crate::active::effect_source::EffectSource;
use crate::definition::effect_id::EffectId;

/// Effect on a creature, like Unreal's `FActiveGameplayEffect`.
///
/// Nothing in it changes as time passes. Its source and tick are those of the last time it was put on, also where its
/// policy extends or stacks it.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ActiveEffect {
  #[state(required)]
  pub effect: EffectId,
  #[state(required)]
  pub source: EffectSource,
  /// Loop tick the effect was applied at.
  pub applied: u64,
  /// Moment the effect ends at; `None` for one that lasts until it is removed.
  pub end: Option<EffectEnd>,
  pub stacks: u16,
}
