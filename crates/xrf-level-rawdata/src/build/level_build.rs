use std::collections::BTreeMap;

use crate::build::level_build_stats::LevelBuildStats;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// A scene built in memory: every file of the level's directory by its path there, `/` between directories, with what
/// the build counted and left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelBuild {
  pub files: BTreeMap<String, Vec<u8>>,
  /// The level compiler's files' counts, where they were made.
  pub stats: Option<LevelBuildStats>,
  /// The parts the build made no entity of, and why; the build goes on without them.
  pub findings: Vec<LevelSceneFinding>,
}
