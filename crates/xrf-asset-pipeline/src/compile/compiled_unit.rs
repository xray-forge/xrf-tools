use crate::record::BuildUnit;
use crate::rule::AssetRefusal;
use crate::tree::AssetWrite;

/// What a compile made of one unit of the rawdata.
pub(crate) enum CompiledUnit {
  Built { record: BuildUnit, write: AssetWrite },
  Refused(AssetRefusal),
}
