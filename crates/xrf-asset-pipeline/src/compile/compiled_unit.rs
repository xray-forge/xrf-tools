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
