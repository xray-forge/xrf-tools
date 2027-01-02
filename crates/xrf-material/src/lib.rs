#![doc = include_str!("../README.md")]

mod material;
mod material_blend;
mod material_normal_map;
mod normal_map_packing;
mod particle_material;
mod standard;
mod terrain;
mod water;

pub use crate::material::Material;
pub use crate::material_blend::MaterialBlend;
pub use crate::material_normal_map::MaterialNormalMap;
pub use crate::normal_map_packing::NormalMapPacking;
pub use crate::particle_material::ParticleMaterial;
pub use crate::standard::{MaterialDetail, MaterialFade, MaterialParallax, MaterialReflection, StandardMaterial};
pub use crate::terrain::{TerrainMaterial, TerrainMaterialLayer};
pub use crate::water::{WaterLayers, WaterMaterial, WaterShading};
