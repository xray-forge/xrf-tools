use serde::Serialize;
use xrf_game_archive::Archived;
use xrf_game_definition::DefinitionChoice;

/// How a modifier changes an attribute's current value, Unreal's `EGameplayModOp`: every addition to the base first,
/// then every factor.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Archived, DefinitionChoice, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModifierOperation {
  /// Adds its magnitude to the base.
  #[archived(tag = 0)]
  Add,
  /// Multiplies the sum by its magnitude.
  #[archived(tag = 1)]
  Multiply,
}
