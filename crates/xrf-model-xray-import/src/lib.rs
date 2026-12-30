#![doc = include_str!("../README.md")]

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod hit_shape;
pub(crate) mod imported_model;
pub(crate) mod model_geometry;
pub(crate) mod model_materials;
pub(crate) mod model_skeleton;
pub(crate) mod model_space;
pub(crate) mod model_vertex;
pub(crate) mod xray_model_import;

#[cfg(test)]
mod tests;

pub use crate::imported_model::ImportedModel;
pub use crate::xray_model_import::XrayModelImport;
