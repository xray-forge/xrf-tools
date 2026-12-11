use crate::record::BuildUnit;
use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::AssetWrite;

/// What a compile made of one file of the rawdata.
pub(crate) enum CompiledAsset {
  Built {
    rule: AssetRule,
    unit: BuildUnit,
    write: AssetWrite,
  },
  Refused(AssetRefusal),
}
