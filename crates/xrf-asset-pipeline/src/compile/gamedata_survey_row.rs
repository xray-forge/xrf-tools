use serde::Serialize;

use crate::rule::AssetRefusal;

/// Counts of the units of one rule or level by their state since the last compile.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataSurveyRow {
  /// Units up to date.
  pub current: usize,
  /// Units with a change since their last build.
  pub stale: usize,
  /// Units never built.
  pub unbuilt: usize,
  /// Change in the first stale unit found.
  pub first_stale: Option<AssetRefusal>,
}

impl GamedataSurveyRow {
  /// Returns the number of units in the row.
  pub fn count(&self) -> usize {
    self.current + self.stale + self.unbuilt
  }

  /// Returns whether every unit of the row is up to date.
  pub fn is_current(&self) -> bool {
    self.stale == 0 && self.unbuilt == 0
  }
}
