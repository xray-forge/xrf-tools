use serde::{Deserialize, Serialize};

use crate::rule::AssetRule;

/// What a compile builds: every unit where nothing is named, else the units of the rules and the levels named, with
/// what they are built from where it is stale. A unit it leaves out stays as the last compile built it, or is named
/// stale.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataTargets {
  pub rules: Vec<AssetRule>,
  /// The levels by the names of their directories, each with every unit in its directory.
  pub levels: Vec<String>,
}

impl GamedataTargets {
  /// Whether nothing is named, so every unit is built.
  pub fn is_everything(&self) -> bool {
    self.rules.is_empty() && self.levels.is_empty()
  }
}
