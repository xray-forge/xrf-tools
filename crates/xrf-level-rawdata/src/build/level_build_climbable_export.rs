use xrf_spawn::AlifeObject;

use crate::provenance::level_scene_finding::LevelSceneFinding;

/// The ladders a build made of the climbable faces, and the parts it could not make one of.
pub(crate) struct LevelBuildClimbableExport {
  pub(crate) entities: Vec<AlifeObject>,
  /// Each part refused, by the name its entity would have, with why.
  pub(crate) findings: Vec<LevelSceneFinding>,
}
