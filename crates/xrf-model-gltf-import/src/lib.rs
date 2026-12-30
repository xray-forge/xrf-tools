#![doc = include_str!("../README.md")]

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod gltf_material_name;
pub(crate) mod gltf_model_import;
pub(crate) mod placed_node;

#[cfg(test)]
mod tests;

pub use crate::gltf_material_name::GltfMaterialName;
pub use crate::gltf_model_import::GltfModelImport;
