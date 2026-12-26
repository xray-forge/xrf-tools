use xrf_collections::BTreeMap;

use crate::build::level_build_stats::LevelBuildStats;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// Scene built in memory: every file of the level's directory by its path there, with `/` between directories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelBuild {
  pub files: BTreeMap<String, Vec<u8>>,
  /// Counts of the level compiler's files, `None` where those were not made.
  pub stats: Option<LevelBuildStats>,
  /// Parts the build left out, with the reasons.
  pub findings: Vec<LevelSceneFinding>,
}
