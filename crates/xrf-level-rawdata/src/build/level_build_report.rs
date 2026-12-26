use serde::Serialize;

use crate::build::level_build_stats::LevelBuildStats;
use crate::build::level_exported_file::LevelExportedFile;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// Files [`crate::LevelBuildExporter::build_to_directory`] wrote and removed, with the build's counts and findings.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelBuildReport {
  pub source: String,
  pub destination: String,
  /// Each file written, its size and what it replaced.
  pub files: Vec<LevelExportedFile>,
  /// Files of an earlier build that were removed, by path in the directory.
  pub removed: Vec<String>,
  /// Counts of `build.prj`, `None` where the build wrote none.
  pub geometry: Option<LevelBuildStats>,
  /// Parts the build left out, with the reasons.
  pub findings: Vec<LevelSceneFinding>,
}
