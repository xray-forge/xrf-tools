use serde::{Deserialize, Serialize};

/// Change of the effects on creature `creature`, a raw id, made at the next tick. `effect` is the name of an effect's
/// definition.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameEffectCommand {
  /// Puts an effect on, by its stacking.
  Apply { creature: u64, effect: String },
  /// Takes an effect off, if it is on.
  Remove { creature: u64, effect: String },
  /// Takes every effect off.
  RemoveAll { creature: u64 },
}
