/// Normals of a surface, in a pair of textures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialNormalMap {
  /// Normal and gloss.
  pub texture: String,
  /// What compression took from the normal, with the height in alpha.
  pub companion: String,
}
