use serde::{Deserialize, Serialize};

use crate::rule::AssetExclusion;

/// What a rawdata tree was decompiled by, and what was left out of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawdataSeed {
  /// The version of the tools that last decompiled into the tree; empty where the caller named none.
  pub tool: String,
  pub excluded: Vec<AssetExclusion>,
}
