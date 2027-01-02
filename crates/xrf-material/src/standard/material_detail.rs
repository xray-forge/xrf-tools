use crate::material_normal_map::MaterialNormalMap;

/// Fine texture repeated over a surface, so that it stays sharp up close.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialDetail {
  /// Texture that multiplies the base colour, doubled, so mid grey leaves it unchanged. Its alpha multiplies the gloss
  /// of the surface's own normal map in the same way, unless the detail's normal map brings a gloss of its own.
  pub texture: String,
  /// Repeats of the detail over one repeat of the base.
  pub scale: f32,
  /// Normals added to those of the surface's own normal map, and drawn only with it.
  pub normal_map: Option<MaterialNormalMap>,
}
