#![doc = include_str!("../README.md")]

mod material;
mod material_blend;
mod particle_material;
mod standard;
mod terrain;
mod water;

pub use crate::material::Material;
pub use crate::material_blend::MaterialBlend;
pub use crate::particle_material::ParticleMaterial;
pub use crate::standard::{
  MaterialDetail, MaterialFade, MaterialNormalMap, MaterialParallax, MaterialReflection, StandardMaterial,
};
pub use crate::terrain::{TerrainMaterial, TerrainMaterialLayer};
pub use crate::water::{WaterLayers, WaterMaterial, WaterShading};
