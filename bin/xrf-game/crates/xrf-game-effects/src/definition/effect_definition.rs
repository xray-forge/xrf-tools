use xrf_game_attributes::AttributeModifier;

use crate::definition::attribute_change::AttributeChange;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_stacking::EffectStacking;

/// An effect as data, Unreal's `UGameplayEffect` asset, immutable once read: the key saves and scripts know it by, how
/// long it lasts, the instant changes it makes once applied, the modifiers it holds while it lasts and how it stacks.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectDefinition {
  pub key: String,
  pub duration: EffectDuration,
  pub changes: Vec<AttributeChange>,
  pub modifiers: Vec<AttributeModifier>,
  pub stacking: EffectStacking,
}
