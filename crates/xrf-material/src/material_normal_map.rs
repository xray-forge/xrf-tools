use crate::normal_map_packing::NormalMapPacking;

/// Normals of a surface in its tangent space: X across the texture, Y along it and Z out of the surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaterialNormalMap {
  pub texture: String,
  pub packing: NormalMapPacking,
  /// Texture that corrects what compression took from the normal, added about mid grey, with the surface's height in
  /// alpha; `None` for a map that needs no correction and brings no height.
  pub correction_texture: Option<String>,
}
