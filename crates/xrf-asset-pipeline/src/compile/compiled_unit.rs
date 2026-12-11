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
  Refused(AssetRefusal),
}
