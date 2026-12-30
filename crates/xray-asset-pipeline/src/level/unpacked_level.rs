use crate::decompile::DecompiledUnit;
use crate::rule::AssetRefusal;

/// Rawdata made from a level's directory.
#[derive(Default)]
pub(crate) struct UnpackedLevel {
  /// The scene, when the level has one that builds, and each file kept as it is.
  pub(crate) units: Vec<DecompiledUnit>,
  /// Files of the directory that no rule takes.
  pub(crate) refused: Vec<AssetRefusal>,
  /// Content of the level's files that the scene would not give back.
  pub(crate) incomplete: Vec<AssetRefusal>,
}
