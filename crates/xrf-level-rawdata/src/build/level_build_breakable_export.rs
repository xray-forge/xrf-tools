use xrf_spawn::AlifeObject;

use crate::build::level_build_breakable_part::LevelBuildBreakablePart;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// The breakables a build made: each part's skeleton, the entities placing them, and the parts it could not make one
/// of.
pub(crate) struct LevelBuildBreakableExport {
  pub(crate) parts: Vec<LevelBuildBreakablePart>,
  pub(crate) entities: Vec<AlifeObject>,
  /// Each part refused, by the name its entity would have, with why.
  pub(crate) findings: Vec<LevelSceneFinding>,
  /// Faces the parts' skeletons left out: degenerate ones and duplicates, a two-sided face's mirror included, which the
  /// editor logs and leaves out too ("duplicate(degenerate) face(s)").
  pub(crate) dropped_faces: usize,
}
