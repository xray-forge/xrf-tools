use serde::{Deserialize, Serialize};

/// Sets the base of the stored attribute named `attribute` of creature `creature`, a raw id, to `value` within the
/// attribute's range.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameAttributeCommand {
  pub creature: u64,
  pub attribute: String,
  pub value: f32,
}
