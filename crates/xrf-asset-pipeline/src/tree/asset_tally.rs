use serde::Serialize;

use crate::tree::asset_write::AssetWrite;

/// How many files one rule made of a run's inputs.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetTally {
  pub written: usize,
  /// The files that already held what the rule gives.
  pub unchanged: usize,
  /// The files of units an earlier compile left up to date, which were not built again.
  pub current: usize,
}

impl AssetTally {
  pub(crate) fn count(&mut self, write: AssetWrite) {
    match write {
      AssetWrite::Written => self.written += 1,
      AssetWrite::Unchanged => self.unchanged += 1,
    }
  }
}
