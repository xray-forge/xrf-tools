use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// File that a run or its rule's source form did not take, with the reason.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetRefusal {
  #[cfg_attr(feature = "typescript-bindings", specta(type = String))]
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
