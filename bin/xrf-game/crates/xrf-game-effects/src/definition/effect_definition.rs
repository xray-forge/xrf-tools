use serde::Serialize;
use xrf_game_attributes::AttributeModifier;
use xrf_game_contract::EffectKind;
use xrf_game_definition::Definition;

use crate::definition::attribute_change::AttributeChange;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_stacking::EffectStacking;

/// What is put on a creature: a medkit's healing, what food gives, a drug's protection. Saves and scripts know it by
/// its definition's name.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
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
