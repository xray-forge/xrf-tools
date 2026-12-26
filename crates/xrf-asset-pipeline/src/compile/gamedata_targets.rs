use serde::{Deserialize, Serialize};

use crate::rule::AssetRule;

/// Selection of units to build: those of the named rules and levels, or every unit when none is named.
///
/// A game spawn also selects the levels it is built from. A unit left out stays as it is, and is reported when stale.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataTargets {
  pub rules: Vec<AssetRule>,
  /// Levels by directory name, each with every unit in its directory.
  pub levels: Vec<String>,
}

impl GamedataTargets {
  /// Returns whether nothing is named, so every unit is built.
  pub fn is_everything(&self) -> bool {
    self.rules.is_empty() && self.levels.is_empty()
  }
}
