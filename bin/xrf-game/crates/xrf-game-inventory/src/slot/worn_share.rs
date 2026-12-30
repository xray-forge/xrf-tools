use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Part of a worn item's modifiers that counts for its wearer.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WornShare {
  /// All of them, whatever the item's condition.
  Full,
  /// As much as is left of the item's condition.
  Condition,
}
