use xrf_material::XraySurfaceTerrain;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::texture::texture_role::TextureRole;

/// Properties a shader table entry gives a static surface, before any texture is requested.
pub(crate) struct StaticSurfacePlan<'a> {
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  pub alpha_reference: u8,
  pub flags: u32,
  /// Textures and their roles, by `StaticSurface` slot from the base to the hemisphere; `None` where unnamed.
  pub slots: [Option<(&'a str, TextureRole)>; 7],
  /// Terrain layers and mask, when the base is named.
  pub terrain: Option<&'a XraySurfaceTerrain>,
  /// Environment cube of an environment-mapped model.
  pub environment: Option<&'a str>,
  /// Lightmap of a blended level surface, bound in the detail slot.
  pub lightmap: Option<&'a str>,
  /// Texture a distorting translucent surface draws into the distortion target.
  pub distortion: Option<&'a str>,
  pub detail_scale: f32,
  /// Lighting model from its texture's descriptor.
  pub material: f32,
  /// Light of a self-lit surface; zero for any other.
  pub emission: f32,
}
