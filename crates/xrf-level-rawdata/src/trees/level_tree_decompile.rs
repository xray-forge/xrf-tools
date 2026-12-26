use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::trees::level_tree_impostor_frame::LevelTreeImpostorFrame;
use crate::trees::level_tree_model_impostor::LevelTreeModelImpostor;
use crate::trees::level_tree_placement::LevelTreePlacement;

/// Decompiled trees of a level: an object per model, and its placements.
pub(crate) struct LevelTreeDecompile {
  /// Models, each at the origin of its own space.
  pub(crate) models: Vec<LevelDecompiledObject>,
  pub(crate) placements: Vec<LevelTreePlacement>,
  /// Impostor strips of the models that have them.
  pub(crate) impostors: Vec<LevelTreeModelImpostor>,
  /// Impostor placements of those models, for `LevelTreeConversion::fit_impostor_boxes`.
  pub(crate) frames: Vec<LevelTreeImpostorFrame>,
  /// Impostors that could not be recovered.
  pub(crate) findings: Vec<LevelSceneFinding>,
}
