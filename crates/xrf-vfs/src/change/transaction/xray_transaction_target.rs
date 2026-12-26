use std::path::PathBuf;

use crate::path::XrayLogicalPath;

/// Target of a write: a logical path, placed by what the search finds for it, or a host path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum XrayTransactionTarget {
  Path(XrayLogicalPath),
  File(PathBuf),
}
