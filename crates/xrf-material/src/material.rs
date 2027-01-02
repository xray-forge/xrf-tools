use crate::standard::StandardMaterial;
use crate::terrain::TerrainMaterial;
use crate::water::WaterMaterial;

/// Drawing of a surface, by the kind of surface it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Material {
  Standard(StandardMaterial),
  Terrain(Box<TerrainMaterial>),
  Water(WaterMaterial),
  /// Never drawn. It keeps its place in a list that surfaces index.
  Invisible,
}

impl Material {
  /// Material without textures, drawn in a flat colour.
  pub const DEFAULT: Self = Self::Standard(StandardMaterial::DEFAULT);

  /// Returns the texture of the surface's own colour, if it has one.
  pub fn get_base_color_texture(&self) -> Option<&str> {
    match self {
      Self::Standard(material) => material.base_color_texture.as_deref(),
      Self::Terrain(terrain) => Some(&terrain.base_color_texture),
      Self::Water(water) => water.base_color_texture.as_deref(),
      Self::Invisible => None,
    }
  }
}

impl Default for Material {
  fn default() -> Self {
    Self::DEFAULT
  }
}

impl From<StandardMaterial> for Material {
  fn from(material: StandardMaterial) -> Self {
    Self::Standard(material)
  }
}

impl From<TerrainMaterial> for Material {
  fn from(material: TerrainMaterial) -> Self {
    Self::Terrain(Box::new(material))
  }
}
