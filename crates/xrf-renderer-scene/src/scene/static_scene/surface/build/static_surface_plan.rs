use xrf_material::TerrainMaterial;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::texture::texture_role::TextureRole;

/// Properties a material gives a static surface, before any texture is requested.
pub(crate) struct StaticSurfacePlan<'a> {
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  pub alpha_reference: f32,
  pub flags: u32,
  /// Normal maps packed with their gloss (`StaticSurface::gloss_normal_maps`).
  pub gloss_normal_maps: u32,
  /// Textures and their roles, by `StaticSurface` slot from the base to the sky visibility; `None` where unnamed.
  pub slots: [Option<(&'a str, TextureRole)>; 7],
  /// Terrain whose layers and mask are bound beside them; `None` for any other material.
  pub terrain: Option<&'a TerrainMaterial>,
  /// Cube texture the surface reflects; `None` for the sky or no reflection.
  pub environment: Option<&'a str>,
  /// Texture a distorting translucent surface draws into the distortion target.
  pub distortion: Option<&'a str>,
  pub detail_scale: f32,
  pub lighting_model: f32,
  /// Light of a self-lit surface; zero for any other.
  pub emission: f32,
}
