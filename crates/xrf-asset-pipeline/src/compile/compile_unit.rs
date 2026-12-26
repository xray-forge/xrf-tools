use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetUnit;

/// Rawdata unit with the files it is compiled from.
pub(crate) struct CompileUnit {
  pub(crate) unit: AssetUnit,
  /// Files ordered by path.
  pub(crate) files: Vec<XrayLogicalPath>,
}
