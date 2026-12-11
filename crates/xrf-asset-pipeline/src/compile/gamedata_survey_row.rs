use serde::Serialize;

use crate::rule::AssetRefusal;

/// How the units of one kind, or of one level, stand against the last compile into a gamedata.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataSurveyRow {
  /// The units up to date.
  pub current: usize,
  /// The units the last compile built that something changed since.
  pub stale: usize,
  /// The units no compile built.
  pub unbuilt: usize,
  /// What changed for the first stale unit the survey met.
  pub first_stale: Option<AssetRefusal>,
}

impl GamedataSurveyRow {
  /// How many units the row counts.
  pub fn count(&self) -> usize {
    self.current + self.stale + self.unbuilt
  }

  /// Whether every unit of the row is up to date.
  pub fn is_current(&self) -> bool {
    self.stale == 0 && self.unbuilt == 0
  }
}
