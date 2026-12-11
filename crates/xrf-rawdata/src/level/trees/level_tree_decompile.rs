use crate::level::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::level::provenance::level_scene_finding::LevelSceneFinding;
use crate::level::trees::level_tree_impostor::LevelTreeImpostor;
use crate::level::trees::level_tree_impostor_frame::LevelTreeImpostorFrame;
use crate::level::trees::level_tree_placement::LevelTreePlacement;

/// A level's trees decompiled: an object per model, and each placement of one.
pub(crate) struct LevelTreeDecompile {
  /// The models, each at the origin of its own space.
  pub(crate) models: Vec<LevelDecompiledObject>,
  pub(crate) placements: Vec<LevelTreePlacement>,
  /// Each model's impostor strips, by its reference, where it has one.
  pub(crate) impostors: Vec<(String, LevelTreeImpostor)>,
  /// Where each model given strips had its impostor stood, for `LevelTreeConversion::fit_impostor_boxes`.
  pub(crate) frames: Vec<LevelTreeImpostorFrame>,
  /// The impostors that did not cut, the model coming back without one.
  pub(crate) findings: Vec<LevelSceneFinding>,
}
