use serde::Serialize;
use xrf_game_attributes::{AttributeAggregate, AttributeId};
use xrf_game_objects::ObjectId;
use xrf_game_state::GameState;

/// Attribute of an inspected creature: its base and value, and the sums of the modifiers on it.
///
/// An immunity or a protection of a damage type that derives from another counts the modifiers of both, as a hit does.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectAttribute {
  pub(crate) attribute: String,
  /// Value without modifiers; null for an attribute that nothing reads of this creature.
  pub(crate) base: Option<f32>,
  /// Value with the modifiers, within the attribute's range; null where the base is.
  pub(crate) value: Option<f32>,
  /// Sum added to the base.
  pub(crate) add: f32,
  /// Product of the factors, applied after the sum.
  pub(crate) multiply: f32,
}

impl GameInspectAttribute {
  /// Lists the attributes of `creature`: each one it stores, and each other one that an effect or a worn item modifies.
  pub(crate) fn list(state: &GameState, creature: ObjectId) -> Vec<Self> {
    state.read_attributes(creature, |values| {
      state
        .static_data
        .attributes
        .iter()
        .filter_map(|(id, definition)| {
          let joined: &[AttributeId] = state
            .static_data
            .health
            .get_rules()
            .find_joined(id)
            .unwrap_or(std::slice::from_ref(&id));
          let sum: AttributeAggregate = values.get_joined_modifiers(joined)?;

          (definition.is_stored() || sum != AttributeAggregate::new(id)).then(|| {
            let base: Option<f32> = state.find_attribute_base(creature, id);

            Self {
              attribute: definition.name.to_string(),
              base,
              value: base.map(|base| values.get_joined(joined, base)),
              add: sum.add,
              multiply: sum.multiply,
            }
          })
        })
        .collect()
    })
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
