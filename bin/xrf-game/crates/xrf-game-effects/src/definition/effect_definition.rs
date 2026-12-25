use xrf_game_attributes::AttributeModifier;
use xrf_game_contract::EffectKind;
use xrf_game_definition::Definition;

use crate::definition::attribute_change::AttributeChange;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_stacking::EffectStacking;

/// What an effect does to the creature it is put on, Unreal's `UGameplayEffect` asset. Saves and scripts know it by its
/// definition's name.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = EffectKind)]
pub struct EffectDefinition {
  /// How long it lasts.
  #[field(default = "instant", unit = "seconds")]
  pub duration: EffectDuration,
  /// What it changes once, as it is put on.
  pub changes: Vec<AttributeChange>,
  /// What it changes for as long as it lasts.
  pub modifiers: Vec<AttributeModifier>,
  /// Which effects it stands in for.
  pub stacking: EffectStacking,
}
