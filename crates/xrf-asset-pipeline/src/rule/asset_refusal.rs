use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// One file a run, or the rule with a form for it, did not take, with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetRefusal {
  pub path: XrayLogicalPath,
  pub reason: String,
}

impl AssetRefusal {
  pub(crate) fn new(path: &XrayLogicalPath, reason: impl Into<String>) -> Self {
    Self {
      path: path.clone(),
      reason: reason.into(),
    }
  }
}

impl Display for AssetRefusal {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(formatter, "{}: {}", self.path, self.reason)
  }
}
