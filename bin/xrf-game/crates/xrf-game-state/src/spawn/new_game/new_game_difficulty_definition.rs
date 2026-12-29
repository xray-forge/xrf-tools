use xrf_game_definition::{Definition, DefinitionReference};

use crate::difficulty::difficulty_kind::DifficultyKind;

/// Preset that a new game starts one difficulty at.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
pub struct NewGameDifficultyDefinition {
  /// Difficulty to choose for.
  pub difficulty: DefinitionReference<DifficultyKind>,
  /// One of its presets.
  pub preset: String,
}
