/// Channels in which a normal map keeps its normal, named from red to alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NormalMapPacking {
  /// X and Y, with Y up the texture and Z worked out from both: an ordinary normal map, as glTF and OpenGL have it.
  #[default]
  Xy,
  /// Gloss, then Z, Y and X, with Y down the texture as DirectX has it. X is in alpha, which BC3 keeps sharpest.
  GlossZyx,
}
