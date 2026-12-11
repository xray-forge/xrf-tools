use crate::decompile::DecompiledUnit;
use crate::rule::AssetRefusal;

/// The rawdata a level's directory gives.
#[derive(Default)]
pub(crate) struct UnpackedLevel {
  /// The scene, where the level comes back from one, and each file kept as it is.
  pub(crate) units: Vec<DecompiledUnit>,
  /// The files of the directory no rule takes.
  pub(crate) refused: Vec<AssetRefusal>,
  /// What the scene would not give back of the files it stands for.
  pub(crate) incomplete: Vec<AssetRefusal>,
}
