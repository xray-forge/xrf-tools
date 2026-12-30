use serde::Serialize;
use xrf_game_contract::EffectKind;
use xrf_game_definition::Definition;

use crate::definition::attribute_change_definition::AttributeChangeDefinition;
use crate::definition::attribute_modifier_definition::AttributeModifierDefinition;
use crate::definition::effect_clock::EffectClock;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_stacking::EffectStacking;

/// Effect on a creature, such as the healing of a medkit, the satiety of food or the protection of a drug. Saves and
/// scripts name it by the name of its definition.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = EffectKind)]
pub struct EffectDefinition {
  /// Time the effect lasts.
  #[field(default = "instant", unit = "seconds")]
  pub duration: EffectDuration,
  /// Clock the duration runs on.
  #[field(default = "simulation")]
  pub clock: EffectClock,
  /// Changes made once, when the effect is put on.
  pub changes: Vec<AttributeChangeDefinition>,
  /// Changes that hold for as long as the effect lasts.
  pub modifiers: Vec<AttributeModifierDefinition>,
  /// Rule for an effect of the same group that is already on the creature.
  pub stacking: EffectStacking,
}
