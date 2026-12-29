use serde::{Deserialize, Serialize};

/// Change of one difficulty of a running game.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DifficultyCommand {
  /// Chooses a preset, which drops the values of the difficulty that were set by hand.
  SetPreset { difficulty: String, preset: String },
  /// Sets the value at `path` by hand, written as in a definition, over the preset chosen.
  SetValue {
    difficulty: String,
    path: String,
    value: String,
  },
}
