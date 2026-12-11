use serde::{Deserialize, Serialize};

use crate::record::build::build_file::BuildFile;

/// What one unit of a build was made from and what it made: the least a build rebuilds at once, such as one kept file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildUnit {
  /// The version of the rule that built it.
  pub version: u32,
  /// The rawdata files it read.
  pub reads: Vec<BuildFile>,
  /// The gamedata files it read, each written by another unit.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub uses: Vec<BuildFile>,
  /// The gamedata files it wrote.
  pub writes: Vec<BuildFile>,
}
