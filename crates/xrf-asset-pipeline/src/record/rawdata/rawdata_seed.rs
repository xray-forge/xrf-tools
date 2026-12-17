use serde::{Deserialize, Serialize};

use crate::rule::AssetPattern;

/// What a rawdata tree was decompiled by, what was left out of it, and what it holds as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawdataSeed {
  /// The version of the tools that last decompiled into the tree; empty where the caller named none.
  pub tool: String,
  pub excluded: Vec<AssetPattern>,
  /// What is held as it is though a rule has sources for it.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub kept: Vec<AssetPattern>,
}
