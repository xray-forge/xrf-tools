use xray_spawn::AlifeObject;

use crate::provenance::level_scene_finding::LevelSceneFinding;

/// Ladders of a build, and the parts refused.
pub(crate) struct LevelBuildClimbableExport {
  pub(crate) entities: Vec<AlifeObject>,
  /// Refused parts, under the names their entities would have.
  pub(crate) findings: Vec<LevelSceneFinding>,
}
