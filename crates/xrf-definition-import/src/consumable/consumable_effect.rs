use crate::consumable::attribute_key::AttributeKey;
use crate::import::definition_text::DefinitionText;

/// An effect a use puts on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ConsumableEffect {
  /// Its changes, each an attribute and what is added to it, made once.
  Instant {
    name: String,
    changes: Vec<(&'static str, f32)>,
  },
  /// One attribute changed by `magnitude` for `seconds`, in place of any other of `group`.
  Lasting {
    name: String,
    group: &'static str,
    attribute: &'static str,
    magnitude: f32,
    seconds: f32,
  },
}

impl ConsumableEffect {
  /// The effect of `booster` at `value` on whoever uses the item `item`.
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

  /// Writes the effect's definition, leaving out what stands at its default.
  pub(crate) fn write(&self, text: &mut DefinitionText) {
    text.push_header(&format!("effect.{}", self.get_name()));

    match self {
      Self::Instant { changes, .. } => {
        for (index, (attribute, amount)) in changes.iter().enumerate() {
          let number: usize = index + 1;

          text.push_field(&format!("changes.{number}.attribute"), attribute);
          text.push_field(&format!("changes.{number}.amount"), amount);
        }
      }
      Self::Lasting {
        group,
        attribute,
        magnitude,
        seconds,
        ..
      } => {
        text.push_field("duration", seconds);
        text.push_field("modifiers.1.attribute", attribute);
        text.push_field("modifiers.1.magnitude", magnitude);
        text.push_field("stacking.group", group);
      }
    }
  }
}
