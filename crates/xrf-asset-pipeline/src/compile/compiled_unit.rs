use crate::record::BuildUnit;
use crate::rule::AssetRefusal;
use crate::tree::AssetWrite;

/// What a compile made of one unit of the rawdata.
pub(crate) enum CompiledUnit {
  Built {
    record: BuildUnit,
    /// What writing each file the record names came to.
    writes: Vec<AssetWrite>,
  },
  /// Left as an earlier compile built it, nothing it was built from or gave having changed since.
  Current(BuildUnit),
  /// Left as it was, though what it was built from or gave changed: a compile not asked to build it builds nothing.
  Stale {
    finding: AssetRefusal,
    /// What the last compile recorded of it, which still names the files it left in the gamedata.
    record: Option<BuildUnit>,
  },
  Refused(AssetRefusal),
}

impl CompiledUnit {
  /// The record of what the unit gives: what it was built as, is current as, or was last built as where it is stale.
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
