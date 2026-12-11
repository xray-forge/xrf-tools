use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetUnit;

/// A unit of the rawdata with the files it is compiled from.
pub(crate) struct CompileUnit {
  pub(crate) unit: AssetUnit,
  /// In the order of their paths.
  pub(crate) files: Vec<XrayLogicalPath>,
}
