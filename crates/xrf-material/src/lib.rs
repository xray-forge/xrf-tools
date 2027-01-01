#![doc = include_str!("../README.md")]

mod descriptor;
mod material;
mod material_blend;
mod standard;
mod surface;
mod terrain;
mod texture;
mod water;

#[cfg(test)]
mod tests;

pub use crate::descriptor::{
  XrayBumpFallback, XrayBumpMode, XrayBumpNaming, XrayBumpOutcome, XrayDetailUsage, XrayMaterialBump,
  XrayMaterialBumpInput, XrayMaterialDeclaration, XrayMaterialDescriptor, XrayMaterialDetail,
};
pub use crate::material::Material;
pub use crate::material_blend::MaterialBlend;
pub use crate::standard::{
  MaterialDetail, MaterialFade, MaterialNormalMap, MaterialParallax, MaterialReflection, StandardMaterial,
};
pub use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission,
  XraySurfaceFade, XraySurfaceSampler, XraySurfaceTerrain, XraySurfaceTerrainLayer,
};
pub use crate::terrain::{TerrainMaterial, TerrainMaterialLayer};
pub use crate::texture::XrayTextureScope;
pub use crate::water::{WaterLayers, WaterMaterial, WaterShading};
