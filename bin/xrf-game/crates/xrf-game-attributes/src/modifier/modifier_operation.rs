use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_game_serialization::StateSerialize;

/// Way a modifier changes an attribute, like Unreal's `EGameplayModOp`. All additions apply to the base first, then all
/// factors.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, StateSerialize, DefinitionChoice, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModifierOperation {
  /// Adds the magnitude to the base.
  #[state(tag = 0)]
  Add,
  /// Multiplies the sum by the magnitude.
  #[state(tag = 1)]
  Multiply,
}
