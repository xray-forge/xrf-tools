use crate::active::active_effect::ActiveEffect;
use crate::active::effect_source::EffectSource;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_id::EffectId;

/// Choice of effects on a creature, like Unreal's `FGameplayEffectQuery`.
#[derive(Clone, Copy, Debug)]
pub enum EffectQuery<'a> {
  /// Every effect.
  All,
  /// One effect.
  Effect(EffectId),
  /// Effects put on by one cause.
  Source(&'a EffectSource),
  /// Effect of the stack group of this name.
  Group(&'a str),
}

impl EffectQuery<'_> {
  /// Returns whether the query chooses `held`, an effect of `definitions`.
  pub(crate) fn matches(self, held: &ActiveEffect, definitions: &EffectDefinitions) -> bool {
    match self {
      Self::All => true,
      Self::Effect(effect) => held.effect == effect,
      Self::Source(source) => held.source == *source,
      Self::Group(group) => definitions
        .get(held.effect)
        .is_some_and(|definition| definition.stacking.group.as_deref() == Some(group)),
    }
  }
}
