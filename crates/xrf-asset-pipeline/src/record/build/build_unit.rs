use serde::{Deserialize, Serialize};

use crate::record::build::build_file::BuildFile;

/// Inputs and outputs of one unit of a build, the smallest thing a build rebuilds alone, such as one kept file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildUnit {
  /// Version of the rule that built it.
  pub version: u32,
  /// Rawdata files it read.
  pub reads: Vec<BuildFile>,
  /// Files from other units that it read: gamedata files, or files handed on through the store.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub uses: Vec<BuildFile>,
  /// Gamedata files it wrote.
  pub writes: Vec<BuildFile>,
  /// Files handed on to later units, such as a level's `build.prj`, which the game does not load. A `dev` compile keeps
  /// them in the gamedata's store ([`BuildRecord::STORE_DIRECTORY`](super::BuildRecord::STORE_DIRECTORY)).
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub gives: Vec<BuildFile>,
}
