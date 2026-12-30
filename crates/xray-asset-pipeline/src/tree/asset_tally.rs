use serde::Serialize;

use crate::tree::asset_write::AssetWrite;

/// Counts of the files that one rule gave in a run.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetTally {
  pub written: usize,
  /// Files that already had the right contents.
  pub unchanged: usize,
  /// Files of units left up to date, which were not built again.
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
