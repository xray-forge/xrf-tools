use serde::Serialize;
use xrf_game_attributes::{AttributeModifier, AttributeRegistry, ModifierOperation};

/// Modifier of an attribute: of an effect as its definition gives it for one stack, or of a worn item as it is now.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectModifier {
  /// Name of the attribute it changes.
  pub(crate) attribute: String,
  /// Way the magnitude applies: `add` or `multiply`.
  pub(crate) operation: ModifierOperation,
  pub(crate) magnitude: f32,
}

impl GameInspectModifier {
  /// Copies `modifier`; `None` for an attribute of another registry.
  pub(crate) fn of(modifier: &AttributeModifier, registry: &AttributeRegistry) -> Option<Self> {
    Some(Self {
      attribute: registry.get(modifier.attribute)?.name.to_string(),
      operation: modifier.operation,
      magnitude: modifier.magnitude,
    })
  }

  /// Describes the modifier by its attribute and number, such as `carry_weight +20`.
  pub(crate) fn describe(&self) -> String {
    format!("{} {}", self.attribute, self.describe_change())
  }

  /// Describes the number alone, such as `+20` or `×0.8`.
  pub(crate) fn describe_change(&self) -> String {
    match self.operation {
      ModifierOperation::Add => format!("{:+}", self.magnitude),
      ModifierOperation::Multiply => format!("×{}", self.magnitude),
    }
  }
}
