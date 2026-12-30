use serde::Serialize;
use xrf_game_attributes::{AttributeAggregate, AttributeRegistry, AttributeValues, CreatureAttributes};

/// Attribute of an inspected creature: its base and value where the creature's row keeps them, and the sums of the
/// modifiers on it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectAttribute {
  pub(crate) attribute: String,
  /// Value without modifiers; null for an attribute whose base comes from a config.
  pub(crate) base: Option<f32>,
  /// Value with the modifiers, within the attribute's range; null where the base is.
  pub(crate) value: Option<f32>,
  /// Sum added to the base.
  pub(crate) add: f32,
  /// Product of the factors, applied after the sum.
  pub(crate) multiply: f32,
}

impl GameInspectAttribute {
  /// Lists the attributes of the creature with the row `row`: each one it stores, and each other one that an effect
  /// modifies.
  pub(crate) fn list(row: Option<&CreatureAttributes>, registry: &AttributeRegistry) -> Vec<Self> {
    let default: CreatureAttributes = CreatureAttributes::default();
    let row: &CreatureAttributes = row.unwrap_or(&default);
    let values: AttributeValues<'_> = AttributeValues::new(registry, Some(row));

    registry
      .iter()
      .filter_map(|(id, definition)| {
        let base: Option<f32> = row.get_base(id, registry);
        let aggregate: Option<&AttributeAggregate> = row.get_aggregate(id);

        (base.is_some() || aggregate.is_some()).then(|| Self {
          attribute: definition.name.to_string(),
          base,
          value: base.map(|_| values.get_value(id)),
          add: aggregate.map_or(0.0, |sum| sum.add),
          multiply: aggregate.map_or(1.0, |sum| sum.multiply),
        })
      })
      .collect()
  }

  /// Rounds `sum` to four significant digits, which hides the error of adding floats and keeps small rates.
  fn round(sum: f32) -> f32 {
    format!("{sum:.3e}").parse().unwrap_or(sum)
  }

  /// Describes the attribute on one line: its value, then what makes it differ from its base.
  pub(crate) fn describe(&self) -> String {
    let mut parts: Vec<String> = Vec::new();
    let is_modified: bool = self.add != 0.0 || self.multiply != 1.0;

    if let Some(base) = self.base.filter(|_| is_modified) {
      parts.push(format!("base {base:.3}"));
    }

    if self.add != 0.0 {
      parts.push(format!("{:+}", Self::round(self.add)));
    }

    if self.multiply != 1.0 {
      parts.push(format!("×{}", Self::round(self.multiply)));
    }

    let changes: String = parts.join(", ");

    match self.value {
      Some(value) if is_modified => format!("{} {value:.3}: {changes}", self.attribute),
      Some(value) => format!("{} {value:.3}", self.attribute),
      None => format!("{}: {changes}", self.attribute),
    }
  }
}
