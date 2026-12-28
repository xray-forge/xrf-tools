use xray_spawn::AlifeObject;

use crate::build::level_build_breakable_part::LevelBuildBreakablePart;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// Breakables of a build: the skeletons, the entities placing them, and the parts refused.
pub(crate) struct LevelBuildBreakableExport {
  pub(crate) parts: Vec<LevelBuildBreakablePart>,
  pub(crate) entities: Vec<AlifeObject>,
  /// Refused parts, under the names their entities would have.
  pub(crate) findings: Vec<LevelSceneFinding>,
  /// Degenerate and duplicate faces the skeletons left out, a two-sided face's mirror included, as the editor leaves
  /// them out ("duplicate(degenerate) face(s)").
  pub(crate) dropped_faces: usize,
}
