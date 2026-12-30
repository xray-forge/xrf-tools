use xrf_game_attributes::{AttributeBase, AttributeModifier, AttributeRegistry};

use crate::definition::attribute_change::AttributeChange;
use crate::definition::effect_clock::EffectClock;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_stacking::EffectStacking;
use crate::definition::stack_policy::StackPolicy;

/// Effect as a game puts it on creatures: its definition, with its attributes found in the game's registry.
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
  pub duration: EffectDuration,
  /// Clock the duration runs on.
  pub clock: EffectClock,
  /// Changes made once, when the effect is put on.
  pub changes: Vec<AttributeChange>,
  /// Changes that hold for as long as the effect lasts.
  pub modifiers: Vec<AttributeModifier>,
  pub stacking: EffectStacking,
}

impl Effect {
  /// Creates the effect of `definition` with the attributes of `registry`.
  ///
  /// It calls `refuse` with the path of the field for each attribute that the registry lacks, which it leaves out, and
  /// for each part that would change nothing.
  pub(crate) fn resolve(
    definition: &EffectDefinition,
    registry: &AttributeRegistry,
    refuse: &mut dyn FnMut(&str, String),
  ) -> Self {
    let EffectDefinition {
      duration,
      clock,
      changes,
      modifiers,
      stacking,
    } = definition;
    let changes: Vec<AttributeChange> = changes
      .iter()
      .enumerate()
      .filter_map(|(index, change)| {
        let path: String = format!("changes.{}.attribute", index + 1);

        match registry.resolve(&change.attribute) {
          Ok(attribute) => {
            if registry
              .get(attribute)
              .is_some_and(|known| known.base == AttributeBase::Configured)
            {
              refuse(
                &path,
                String::from("is a rate or a factor, with no value to change at once: write it under modifiers"),
              );
            }

            Some(AttributeChange {
              attribute,
              amount: change.amount,
            })
          }
          Err(message) => {
            refuse(&path, message);

            None
          }
        }
      })
      .collect();
    let modifiers: Vec<AttributeModifier> = modifiers
      .iter()
      .enumerate()
      .filter_map(|(index, modifier)| {
        registry
          .resolve_modifier(modifier)
          .map_err(|message| refuse(&format!("modifiers.{}.attribute", index + 1), message))
          .ok()
      })
      .collect();

    if *duration == EffectDuration::Instant && !definition.modifiers.is_empty() {
      refuse(
        "modifiers",
        String::from("hold while an effect lasts, and this one is instant: give it a duration"),
      );
    }

    if *clock != EffectClock::default() && !matches!(duration, EffectDuration::HasDuration(_)) {
      refuse(
        "clock",
        String::from("runs a duration in seconds, and this effect has none"),
      );
    }

    if stacking.limit.is_some() && stacking.policy != StackPolicy::Stack {
      refuse("stacking.limit", String::from("counts only under the 'stack' policy"));
    }

    Self {
      duration: *duration,
      clock: *clock,
      changes,
      modifiers,
      stacking: stacking.clone(),
    }
  }
}
