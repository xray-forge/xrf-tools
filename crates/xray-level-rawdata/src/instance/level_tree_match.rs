use std::path::PathBuf;

/// Library tree the scene places instead of a decompiled tree model.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelTreeMatch {
  /// Reference the decompiled model would have had.
  pub model: String,
  /// Reference of the library tree.
  pub reference: String,
  /// File the library tree was read from.
  pub path: PathBuf,
  /// Share of the tree's rendered area found in the model, from 0 to 1.
  pub coverage: f64,
  /// Root mean square distance, in metres, between the tree's corners and the model's.
  pub error: f64,
}
