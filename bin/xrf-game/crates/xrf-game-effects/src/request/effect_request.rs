use xrf_game_serialization::StateSerialize;

use crate::active::effect_source::EffectSource;
use crate::definition::effect_id::EffectId;

/// Request to change the effects on a creature.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub enum EffectRequest {
  /// Puts `effect` on, by its stacking.
  #[state(tag = 0)]
  Apply {
    #[state(required)]
    effect: EffectId,
    #[state(required)]
    source: EffectSource,
  },
  /// Takes `effect` off with all its stacks, if it is on.
  #[state(tag = 1)]
  Remove {
    #[state(required)]
    effect: EffectId,
  },
  /// Takes every effect off.
  #[state(tag = 2)]
  RemoveAll,
}
