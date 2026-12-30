use serde::{Deserialize, Serialize};

use crate::rule::AssetPattern;

/// Tools and options of the decompile that wrote a rawdata tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawdataSeed {
  /// Version of the tools that last decompiled into the tree; empty when the caller named none.
  pub tool: String,
  pub excluded: Vec<AssetPattern>,
  /// Files kept as they are although a rule has sources for them.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub kept: Vec<AssetPattern>,
}
