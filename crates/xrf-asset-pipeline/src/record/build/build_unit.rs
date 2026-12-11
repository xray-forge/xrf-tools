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
  /// The files another unit gave that it read: gamedata files, or files handed on through the store.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub uses: Vec<BuildFile>,
  /// The gamedata files it wrote.
  pub writes: Vec<BuildFile>,
  /// The files it handed on to later units, which the game does not load: a level's `build.prj` and the like. A `dev`
  /// compile keeps them in the gamedata's store ([`BuildRecord::STORE_DIRECTORY`](super::BuildRecord::STORE_DIRECTORY)).
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub gives: Vec<BuildFile>,
}
