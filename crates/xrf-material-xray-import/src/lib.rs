#![doc = include_str!("../README.md")]

mod surface;
mod xray_material_import;
mod xray_material_resolver;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::surface::XraySurfaceResolver;
pub use crate::xray_material_import::XrayMaterialImport;
pub use crate::xray_material_resolver::XrayMaterialResolver;
