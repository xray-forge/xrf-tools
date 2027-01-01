use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};

use xrf_vfs::XrayLogicalPath;

use crate::rule::asset_finding::AssetFinding;

/// Reason a file or a unit is not converted. A run goes on without it and reports it as an [`AssetFinding`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AssetError {
  pub(crate) path: XrayLogicalPath,
  reason: String,
}

impl AssetError {
  pub(crate) fn new(path: &XrayLogicalPath, reason: impl Into<String>) -> Self {
    Self {
      path: path.clone(),
      reason: reason.into(),
    }
  }
}

impl Display for AssetError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(formatter, "{}: {}", self.path, self.reason)
  }
}

impl Error for AssetError {}

impl From<AssetError> for AssetFinding {
  fn from(error: AssetError) -> Self {
    Self {
      path: error.path,
      reason: error.reason,
    }
  }
}
