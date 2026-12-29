use serde::Serialize;
use xrf_collections::OrderedMap;
use xrf_game_definition::Definition;

use crate::difficulty::difficulty_kind::DifficultyKind;
use crate::difficulty::difficulty_preset::DifficultyPreset;

/// Difficulty of the game, a set of values that are chosen together. Two difficulties never set the same value.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = DifficultyKind)]
pub struct DifficultyDefinition {
  /// Preset of a game that chooses none.
  pub default: String,
  /// Its presets by name, each with its values, in the order a menu lists them.
  pub presets: OrderedMap<String, DifficultyPreset>,
}
