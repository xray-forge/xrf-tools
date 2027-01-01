#![doc = include_str!("../README.md")]

mod descriptor;
mod surface;
mod texture;
mod xray_material_import;
mod xray_material_resolver;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::descriptor::{
  XrayBumpFallback, XrayBumpMode, XrayBumpNaming, XrayBumpOutcome, XrayDetailUsage, XrayMaterialBump,
  XrayMaterialBumpInput, XrayMaterialDeclaration, XrayMaterialDescriptor, XrayMaterialDetail,
};
pub use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission,
  XraySurfaceFade, XraySurfaceResolver, XraySurfaceSampler, XraySurfaceTerrain, XraySurfaceTerrainLayer,
};
pub use crate::texture::XrayTextureScope;
pub use crate::xray_material_import::XrayMaterialImport;
pub use crate::xray_material_resolver::XrayMaterialResolver;
