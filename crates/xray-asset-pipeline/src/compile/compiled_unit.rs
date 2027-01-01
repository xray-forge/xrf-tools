use crate::record::BuildUnit;
use crate::rule::{AssetError, AssetFinding};
use crate::tree::AssetWrite;

/// Result of settling one unit of the rawdata.
pub(crate) enum CompiledUnit {
  Built {
    record: BuildUnit,
    /// Result of writing each file the record names.
    writes: Vec<AssetWrite>,
  },
  /// Up to date: nothing it was built from or gave has changed since an earlier compile.
  Current(BuildUnit),
  /// Out of date, but not selected to be built.
  Stale {
    finding: AssetFinding,
    /// Record of its last build, which names the files it left in the gamedata.
    record: Option<BuildUnit>,
  },
  Refused(AssetError),
}

impl CompiledUnit {
  /// Finds the record of the files the unit gives; for a stale unit, that of its last build.
  pub(crate) fn find_record(&self) -> Option<&BuildUnit> {
    match self {
      Self::Built { record, .. }
      | Self::Current(record)
      | Self::Stale {
        record: Some(record), ..
      } => Some(record),
      Self::Stale { record: None, .. } | Self::Refused(_) => None,
    }
  }
}
