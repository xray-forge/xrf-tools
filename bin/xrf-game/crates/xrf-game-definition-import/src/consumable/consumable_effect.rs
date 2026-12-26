use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_effects::EffectDefinition;

use crate::consumable::attribute_key::AttributeKey;

/// Effect of using a consumable.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ConsumableEffect {
  /// Immediate changes, each an attribute and the amount added to it.
  Instant {
    name: String,
    changes: Vec<(&'static str, f32)>,
  },
  /// One attribute changed by `magnitude` for `seconds`, replacing any other effect of `group`.
  Lasting {
    name: String,
    group: &'static str,
    attribute: &'static str,
    magnitude: f32,
    seconds: f32,
  },
}

impl ConsumableEffect {
  /// Creates the effect of `booster` at `value` for the item `item`.
  pub(crate) fn of_booster(item: &str, booster: &AttributeKey, value: f32, seconds: f32) -> Self {
    Self::Lasting {
      name: format!("{item}_{}", booster.key),
      group: booster.key,
      attribute: booster.attribute,
      magnitude: booster.get_amount(value),
      seconds,
    }
  }

  pub(crate) fn get_name(&self) -> &str {
    match self {
      Self::Instant { name, .. } | Self::Lasting { name, .. } => name,
    }
  }

  pub(crate) fn write(&self) -> WrittenDefinition {
    let mut effect: DefinitionWriter = DefinitionWriter::new::<EffectDefinition>();

    match self {
      Self::Instant { changes, .. } => {
        for (index, (attribute, amount)) in changes.iter().enumerate() {
          let number: usize = index + 1;

          effect.write(&format!("changes.{number}.attribute"), attribute);
          effect.write(&format!("changes.{number}.amount"), amount);
        }
      }
      Self::Lasting {
        group,
        attribute,
        magnitude,
        seconds,
        ..
      } => {
        effect.write("duration", seconds);
        effect.write("modifiers.1.attribute", attribute);
        effect.write("modifiers.1.magnitude", magnitude);
        effect.write("stacking.group", group);
      }
    }

    effect.finish()
  }
}
