use serde::Serialize;
use xrf_game_archive::Archived;
use xrf_game_definition::DefinitionChoice;

/// Way a modifier changes an attribute, like Unreal's `EGameplayModOp`. All additions apply to the base first, then all
/// factors.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Archived, DefinitionChoice, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModifierOperation {
  /// Adds the magnitude to the base.
  #[archived(tag = 0)]
  Add,
  /// Multiplies the sum by the magnitude.
  #[archived(tag = 1)]
  Multiply,
}
