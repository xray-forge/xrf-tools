use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::mount::XrayMountMode;

/// Place to read from, and the way it becomes mounts.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayRoot {
  /// Host path, kept native rather than rendered as text.
  pub path: PathBuf,
  /// Way this path becomes mounts, `Auto` by default.
  #[serde(default)]
  pub mode: XrayMountMode,
}

impl XrayRoot {
  pub fn new(path: PathBuf, mode: XrayMountMode) -> Self {
    Self { path, mode }
  }
}
