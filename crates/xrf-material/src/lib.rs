#![doc = include_str!("../README.md")]

mod material;
mod surface;
mod texture;

#[cfg(test)]
mod tests;

pub use crate::material::{
  XrayBumpFallback, XrayBumpMode, XrayBumpNaming, XrayBumpOutcome, XrayDetailUsage, XrayMaterialBump,
  XrayMaterialBumpInput, XrayMaterialDeclaration, XrayMaterialDescriptor, XrayMaterialDetail,
};
pub use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission,
  XraySurfaceFade, XraySurfaceSampler, XraySurfaceTerrain, XraySurfaceTerrainLayer,
};
pub use crate::texture::{XrayReducedTextures, XrayTextureScope};
